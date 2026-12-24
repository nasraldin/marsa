"""Reduce local Xcode traces to target-only counters without exporting host identifiers."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile
from xml.etree import ElementTree

from summarize import percentiles


def table(folder, template, schema):
    trace = folder / (template + ".trace")
    with tempfile.TemporaryDirectory() as temp:
        command = ["xcrun", "xctrace", "export", "--input", trace]
        toc = Path(temp) / "toc.xml"
        data = Path(temp) / "table.xml"
        subprocess.run([*command, "--toc", "--output", toc], check=True, stdout=subprocess.DEVNULL)
        launch = ElementTree.parse(toc).find(".//process[@type='launched']")
        if launch is None or not launch.get("name", "").startswith("native-"):
            raise ValueError("expected a launched native fixture")
        process = f"{launch.get('name')} ({launch.get('pid')})"
        xpath = f'/trace-toc/run[@number="1"]/data/table[@schema="{schema}"]'
        subprocess.run([*command, "--xpath", xpath, "--output", data],
                       check=True, stdout=subprocess.DEVNULL)
        tree = ElementTree.parse(data)
    refs = {node.get("id"): node for node in tree.iter() if "id" in node.attrib}

    def resolve(node):
        return refs.get(node.get("ref"), node)

    for row in tree.iter("row"):
        owner = row.find("process")
        if owner is not None and resolve(owner).get("fmt") == process:
            yield row, resolve


def report(folder):
    terms = ["collect_rows", "render_snapshot", "render_table", "uniform_list", "line_element"]
    counts = dict.fromkeys(terms, 0)
    samples = 0
    for row, resolve in table(folder, "Time Profiler", "time-profile"):
        trace = row.find("tagged-backtrace")
        if trace is None:
            continue
        samples += 1
        stack = " ".join(resolve(frame).get("name", "") for frame in resolve(trace).findall("frame"))
        for term in terms:
            counts[term] += int(term in stack)
    ranges = []
    for row, resolve in table(folder, "Metal System Trace", "metal-gpu-intervals"):
        state = row.find("gpu-state")
        if state is None or resolve(state).text != "Active":
            continue
        start = int(resolve(row.find("start-time")).text)
        duration = int(resolve(row.find("duration")).text)
        ranges.append((start, start + duration))
    if not ranges or not samples:
        raise ValueError("no samples from the launched fixture")
    # GPU channels can overlap in time. Count the union once.
    active, last = 0, 0
    for start, end in sorted(ranges):
        active += max(0, end - max(last, start))
        last = max(last, end)
    return dict(samples=samples, inclusive_stack_samples=counts, active_intervals=len(ranges),
                interval_ns_p50_p95_p99=percentiles([end - start for start, end in ranges]),
                active_union_ns=active, first_ns=min(ranges)[0], last_ns=last)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    print(json.dumps(report(parser.parse_args().folder), indent=2))
