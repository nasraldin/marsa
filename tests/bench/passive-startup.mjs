// Exercise the unmodified GUI entry point over isolated owner and demand sockets.
// Run from the repository root on macOS. No owner or external engine participates.
import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import { chmodSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http2';
import { createServer as createSocket } from 'node:net';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const [binary, mode, filter] = process.argv.slice(2);
if (!['default', 'preview'].includes(mode)) {
  throw new Error('Usage: node tests/bench/passive-startup.mjs <marsa-gui> default|preview [case]');
}
if (!binary || process.platform !== 'darwin') throw new Error('Expected a macOS marsa-gui executable');
const exe = resolve(binary);
const seen = new Map();
function message(type, input) {
  const key = type + input;
  if (!seen.has(key)) {
    const bytes = execFileSync(process.env.PROTOC || 'protoc', [
      '-Icrates/marsa-proto/proto', '--encode=marsa.v1.' + type, 'marsa/v1/events.proto',
    ], { input });
    const header = Buffer.alloc(5);
    header.writeUInt32BE(bytes.length, 1);
    seen.set(key, Buffer.concat([header, bytes]));
  }
  return seen.get(key);
}

const complete = '[ui]\nsetup_complete = true';
const cases = [
  { name: 'stopped' },
  { name: 'legacy-stop-race', minor: 14, state: 'READY', race: true },
  { name: 'ready-no-vm-stats', state: 'READY' },
  { name: 'legacy-no-passive-api', minor: 12, state: 'READY' },
  { name: 'legacy-passive-api', minor: 13, state: 'READY' },
  { name: 'idle', state: 'IDLE' },
  { name: 'paused', state: 'PAUSED' },
  { name: 'reconnect', reconnect: true },
  { name: 'selected-external', environment: 'test\nunix:///private/tmp/marsa-fixture-unavailable' },
  { name: 'failed', state: 'FAILED' },
  { name: 'new', settings: '' },
  { name: 'broken', settings: '[ui' },
  { name: 'no-setup-api', minor: 11 },
  { name: 'remote', environment: 'office\nssh://demo@localhost' },
  { name: 'corrupt-selection', environment: 'no address' },
  { name: 'sleep-wake', sleepWake: true },
  { name: 'disconnected', offline: true },
];
if (mode === 'preview') cases.push({ name: 'stats-recovery', state: 'READY', recover: true });
// Optional load probe. Encode outside the timed child process.
if (filter === 'stats-steady' && mode === 'preview') {
  cases.push({ name: filter, state: 'READY', steady: true });
}
const selected = cases.filter(({ name }) => !filter || name === filter);
if (!selected.length) throw new Error('Unknown case');

async function exercise({
  name, state = 'STOPPED', minor = 20, settings = complete,
  environment, race, sleepWake, offline, reconnect, recover, steady,
}) {
  const home = mkdtempSync('/private/tmp/marsa-passive-');
  const run = home + '/.marsa/run';
  mkdirSync(run, { recursive: true, mode: 0o700 });
  if (environment) writeFileSync(home + '/.marsa/desktop-environment', environment);
  const version = message('VersionResponse', 'api_major:1 api_minor:' + minor);
  const prefs = message('SettingsSnapshot', 'revision:1 settings_toml:' + JSON.stringify(settings));
  const snapshot = id => message('DaemonEvent',
    `stream_id:"${id}" sequence:1 snapshot { settings_revision:1 engine { state: ENGINE_STATE_${state} } }`);
  const stats = [];
  const stableUsage = steady && Array.from({ length: 60 }, (_, i) =>
    message('VmStatsSample', `observed_at_unix_millis:${i + 1} cpu_busy_nanos:${i * 1000}
      memory_used_bytes:128 memory_total_bytes:1024 disk_used_bytes:1024 disk_total_bytes:4096`));
  let publish, delivered = 0;
  const stop = message('DaemonEvent', 'stream_id:"a" sequence:2 engine { state: ENGINE_STATE_STOPPED }');
  const subscribers = new Set();
  const counts = {};
  let demand = 0, raced = false;
  const docker = createSocket(s => { demand++; s.destroy(); });
  const owner = createServer();
  owner.on('stream', (stream, headers) => {
    stream.on('error', () => {}); // process shutdown can cancel outstanding requests
    stream.resume();
    const path = headers[':path'].replace(/^\/marsa\.v1\./, '');
    counts[path] = (counts[path] || 0) + 1;
    stream.respond({ ':status': 200, 'content-type': 'application/grpc' }, { waitForTrailers: true });
    if (path === 'Events/Subscribe') {
      subscribers.add(stream);
      stream.on('close', () => subscribers.delete(stream));
      const first = !reconnect || counts[path] <= 2;
      stream.write(snapshot(first ? 'a' : 'b'));
      if (first && reconnect) {
        // A non-transient failure invalidates each store. Both owners must
        // re-read settings once when the replacement daemon connects.
        stream.on('wantTrailers', () => stream.sendTrailers({ 'grpc-status': '13' }));
        setTimeout(() => { if (!stream.destroyed) stream.end(); }, 250);
      }
      if (sleepWake) {
        stream.write(message('DaemonEvent', 'stream_id:"a" sequence:2 host { kind: HOST_EVENT_KIND_WILL_SLEEP }'));
        stream.write(message('DaemonEvent', 'stream_id:"a" sequence:3 host { kind: HOST_EVENT_KIND_WOKE }'));
      }
      return;
    }
    if (race && !raced && path === 'Stats/DockerOverview') {
      raced = true;
      for (const feed of subscribers) feed.write(stop);
    }
    if (path === 'Stats/VmStats') {
      stats.push(Math.round(performance.now() - start));
      if (steady) {
        publish = tick => stream.write(tick);
        return;
      }
      if (recover && stats.length === 2) {
        stream.write(message('VmStatsSample', 'memory_used_bytes:42'));
        return;
      }
    }
    const response = path === 'Meta/Version' ? version : path === 'Settings/Get' ? prefs : null;
    const status = response ? '0' : (recover && path === 'Stats/VmStats' ? '14' : '12');
    stream.on('wantTrailers', () => stream.sendTrailers({ 'grpc-status': status }));
    stream.end(response);
  });
  const address = run + '/marsad.sock';
  const activation = run + '/docker.sock';
  if (!offline) {
    await once(owner.listen(address), 'listening');
    chmodSync(address, 0o600);
  }
  await once(docker.listen(activation), 'listening');
  chmodSync(activation, 0o600);

  // The discovery code also checks provider sockets in the account's real home.
  // Only allow outbound traffic to this fixture's sockets, and never launch a sibling daemon.
  const profile = `(version 1)(allow default)(deny network-outbound)
    (allow network-outbound (remote unix-socket (subpath "${home}")))
    (deny process-exec (regex #"/marsad$"))`;
  const start = performance.now();
  const child = spawn('/usr/bin/sandbox-exec', ['-p', profile, exe], {
    env: { HOME: home, PATH: '/usr/bin:/bin', DOCKER_HOST: 'unix://' + activation },
    stdio: ['ignore', 'ignore', 'inherit'],
  });
  const exit = once(child, 'exit');
  try {
    while (!offline && !counts['Settings/Get'] && performance.now() - start < 8000
        && child.exitCode === null && child.signalCode === null) {
      await sleep(20);
    }
    if (steady) {
      await sleep(5000);
      const sample = () => {
        if (process.env.MARSA_SAMPLE_PID) {
          const raw = execFileSync(process.env.MARSA_SAMPLE_PID, [String(child.pid)]);
          console.log(JSON.stringify({ t: Math.round(performance.now() - start), delivered, ...JSON.parse(raw) }));
        }
      };
      sample();
      for (const tick of stableUsage) {
        if (!publish) break;
        publish(tick);
        delivered++;
        await sleep(50);
        if (delivered % 10 === 0) sample();
      }
    } else if (filter === 'stopped' && process.env.MARSA_SAMPLE_PID) {
      await sleep(5000);
      for (let i = 0; i <= 40; i++) {
        if (i) await sleep(500);
        const sample = execFileSync(process.env.MARSA_SAMPLE_PID, [String(child.pid)]);
        console.log(JSON.stringify({ t: Math.round(performance.now() - start), ...JSON.parse(sample) }));
      }
    } else {
      await sleep(recover ? 6500 : reconnect ? 3000 : 1500);
    }
    const running = child.exitCode === null && child.signalCode === null;
    const expected = mode === 'preview' && ['READY', 'IDLE'].includes(state) ? 1 : 0;
    const statsOK = recover ? stats.length === 2 && stats[1] - stats[0] >= 4900
      : race ? stats.length <= 1 : stats.length === expected;
    const expectedSubscriptions = reconnect ? 4 : 2;
    const connected = subscribers.size === 2 && counts['Settings/Get'] === expectedSubscriptions
      && counts['Events/Subscribe'] === expectedSubscriptions;
    const passed = Boolean(running && !counts['Engine/Start'] && !counts['Engine/Restart']
      && (!steady || delivered === 60) && !demand && statsOK && (offline || connected) && (!race || raced)
      && (minor >= 13 || !counts['Stats/DockerOverview']));
    console.log(JSON.stringify({ name, counts, demand, running, stats,
      elapsed_ms: Math.round(performance.now() - start), passed }));
    if (!passed) process.exitCode = 1;
  } finally {
    child.kill();
    await exit;
    docker.close();
    owner.close();
    rmSync(home, { recursive: true });
  }
}

for (const scenario of selected) await exercise(scenario);
