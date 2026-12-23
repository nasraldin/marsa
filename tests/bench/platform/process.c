// macOS process counters for the qualification scripts. Use SDK layouts and
// mach timebase conversion. Values are cumulative, scoped to the supplied PID.
#include <libproc.h>
#include <mach/mach_time.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/resource.h>

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    const int pid = atoi(argv[1]);
    struct rusage_info_v6 r = {0};
    struct proc_taskinfo t = {0};
    struct proc_fdinfo fds[4096];
    mach_timebase_info_data_t tb;
    if (pid <= 0 || mach_timebase_info(&tb) != KERN_SUCCESS ||
        proc_pid_rusage(pid, RUSAGE_INFO_V6, (rusage_info_t *)&r)) return 1;
    int threads = proc_pidinfo(pid, PROC_PIDTASKINFO, 0, &t, sizeof t);
    int bytes = proc_pidinfo(pid, PROC_PIDLISTFDS, 0, fds, sizeof fds);
    printf("{\"cpu_ns\":%.0f,\"rss\":%llu,\"footprint\":%llu,\"peak\":%llu,"
           "\"read\":%llu,\"written\":%llu,\"energy_nj\":%llu,\"wakeups\":%llu,"
           "\"threads\":%d,\"fds\":%d}\n",
           (double)(r.ri_user_time + r.ri_system_time) * tb.numer / tb.denom,
           r.ri_resident_size, r.ri_phys_footprint, r.ri_lifetime_max_phys_footprint,
           r.ri_diskio_bytesread, r.ri_diskio_byteswritten, r.ri_energy_nj,
           r.ri_interrupt_wkups, threads == sizeof t ? t.pti_threadnum : -1,
           bytes > 0 && bytes < (int)sizeof fds ? bytes / (int)sizeof *fds : -1);
}
