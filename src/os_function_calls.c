// SPDX-License-Identifier: Apache-2.0

#include <stdint.h>

#if defined(__APPLE__) || defined(__linux__) || defined(__FreeBSD__) || defined(__OpenBSD__) || defined(__NetBSD__) || defined(__DragonFly__) || defined(_AIX) || defined(__ANDROID__)
#include <sys/resource.h>

// macOS: bytes https://unix.stackexchange.com/q/30940
// BSD: kilobytes http://stackoverflow.com/q/40773924/781723, https://man.openbsd.org/getrusage.2, https://man.netbsd.org/getrusage.2
// Linux: kilobytes http://stackoverflow.com/q/12050913/781723, https://www.gnu.org/software/libc/manual/html_node/Resource-Usage.html
// AIX: kilobytes https://www.ibm.com/docs/en/aix/7.3.0#getrusage_64__row-d3e114410
// Solaris: zero, doesn't return memory usage https://docs.oracle.com/cd/E36784_01/html/E36874/getrusage-3c.html

#if defined(__DragonFly__)
#include <sys/user.h>
#include <sys/sysctl.h>
#include <unistd.h>

// Work around for short-lived processes which otherwise can read 0.
// See schedclock() in sys/kern/kern_clock.c.
static int64_t currentResidentBytes(void) {
    struct kinfo_proc kp;
    size_t len = sizeof(kp);
    int mib[4] = { CTL_KERN, KERN_PROC, KERN_PROC_PID, (int) getpid() };
    if (sysctl(mib, 4, &kp, &len, NULL, 0) != 0 || len < sizeof(kp))
        return 0;
    return (int64_t) kp.kp_vm_rssize * (int64_t) getpagesize(); // pages to bytes
}
#endif

int64_t getMemoryUsage(void) {
    struct rusage usage;
    int64_t bytes;
    if (0 != getrusage(RUSAGE_SELF, &usage))
        return 0;
#if defined(__APPLE__)
    bytes = (int64_t) usage.ru_maxrss; // bytes
#else
    bytes = (int64_t) usage.ru_maxrss * 1024; // kilobytes to bytes
#endif
#if defined(__DragonFly__)
    {
        int64_t resident = currentResidentBytes();
        if (resident > bytes)
            bytes = resident;
    }
#endif
    return bytes;
}

#elif defined(_WIN32)
#include <windows.h>
#include <psapi.h>

// Windows: bytes https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters

int64_t getMemoryUsage(void) {
    PROCESS_MEMORY_COUNTERS info;
    if (!GetProcessMemoryInfo( GetCurrentProcess(), &info, sizeof(info) )) {
        return 0;
    }
    if ((uint64_t) info.PeakWorkingSetSize > (uint64_t) INT64_MAX) {
        return INT64_MAX;
    }
    return (int64_t) info.PeakWorkingSetSize; // bytes
}

#elif defined(__HAIKU__)
#include <OS.h>

// Haiku: getrusage() zeroes ru_maxrss and the kernel keeps no peak, so sum the
// RAM-resident bytes of the team's areas and keep the largest value seen across
// calls. This is a lower bound on the true peak. ram_size counts whole backing
// caches, so pages shared with other teams (e.g. libraries) are included.

static int64_t peakBytes = 0;

int64_t getMemoryUsage(void) {
    area_info info;
    ssize_t cookie = 0;
    int64_t bytes = 0;
    int64_t seen;
    while (get_next_area_info(B_CURRENT_TEAM, &cookie, &info) == B_OK)
        bytes += (int64_t) info.ram_size; // bytes

    seen = __atomic_load_n(&peakBytes, __ATOMIC_RELAXED);
    while (bytes > seen) {
        if (__atomic_compare_exchange_n(&peakBytes, &seen, bytes, 0, __ATOMIC_RELAXED, __ATOMIC_RELAXED))
            return bytes;
        // seen now holds the other thread's value; retry if ours is still larger
    }
    return seen;
}

#else

#warning "Rust crate `app-memory-usage-fetcher` doesn't support this operating system. Maybe file an issue at https://github.com/rjzak/app-memory-usage-fetcher/issues?"

int64_t getMemoryUsage(void) {
    return -1;
}

#endif