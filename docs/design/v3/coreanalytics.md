# What triggered the CoreAnalytics diagnostic

**Finding on macOS 27.3.1, M1 Max.** A burst of Metal command queue creation reproduced `Context leak detected, CoreAnalytics returned false` independently of GPUI. The V2 gallery created a separate native snapshot window for every scene without giving the event loop a turn to release native objects. One window rendered the four language and appearance variants. The number of windows mattered more than the size of the inventory.

## Controls

Each row below was a new process. Window counts refer to scenes in a single invocation. No diagnostic filter was applied.

| Run | Work | Observed line |
|---|---|---|
| Original and V1 | 86 windows each, 344 captures each | Absent in both |
| V2 at e0bf3bd8 | 107 windows, 428 captures | Present once |
| V3 third pass and release gallery | 141 windows each, 564 captures and four after switching | Absent in both |
| AppKit alone | 64, 108 and 150 titled windows closed one by one, with and without a CAMetalLayer | Absent |
| Metal alone | Allocate and immediately release 107 or 140 command queues | Absent |
| Metal alone | Keep all 107 or 140 queues alive through allocation | Present in each run |

In the AppKit control, closing 150 windows in a single outer autorelease pool left 150 entries in `NSApp.windows` at the end of that pool's body. A per-iteration pool and `CATransaction.flush()` left zero. These are observations under those two conditions. They do not isolate which drain was responsible. Smaller held-queue controls including 86 and 99 were quiet. These counts are observations on this host, not a portable Metal limit.

### Trace

LLDB stopped at the diagnostic in a V2 gallery run after 396 captured variants. The thread printing the matching string had these callers, shown from the application inward.

```text
gpui_macos::window::MacWindow::open
gpui_apple::metal_renderer::MetalRenderer::new_internal
AGXG13XFamilyDevice newCommandQueue
IOGPUMetalCommandQueue initWithDevice:descriptor:args:argsSize:
IOGPUCommandQueueCreate
IOGPULogLeak
```

The pinned [macOS window](../../../third-party/gpui/gpui-pre-macos-0.3.16/src/window.rs) creates the [Metal renderer](../../../third-party/gpui/gpui-pre-apple-0.3.16/src/metal_renderer.rs), which requests a queue. No event, status, log or Docker subscription exists in the standalone Metal control. The wording comes from the system framework. Its appearance in the gallery was sensitive to how the harness scheduled window teardown.

### Minimal independent reproduction

Save this Objective-C source as `queues.m` in a temporary directory. Compile with `xcrun clang -fobjc-arc -framework Foundation -framework Metal queues.m -o queues`. Run `./queues 107 0` and `./queues 107 1`. The second argument controls retaining queues. The probe deliberately retains a bounded number of queues and releases them on exit.

```objective-c
#import <Foundation/Foundation.h>
#import <Metal/Metal.h>
int main(int argc, char **argv) {
    if (argc != 3) return 1;
    @autoreleasepool {
        id<MTLDevice> device = MTLCreateSystemDefaultDevice();
        NSMutableArray *live = [NSMutableArray array];
        int count = atoi(argv[1]);
        if (count < 1 || count > 150) return 1;
        for (int i = 0; i < count; i++) {
            @autoreleasepool {
                id<MTLCommandQueue> q = [device newCommandQueue];
                if (!q) return 2;
                if (atoi(argv[2])) [live addObject:q];
            }
        }
        printf("Held %lu\n", (unsigned long)live.count);
        [live removeAllObjects];
    }
}
```

## Change and limits

[The gallery](../../../crates/marsa-gui/src/desktop/review.rs) now removes its window, drops its strong Desktop handle, yields for 10 ms, and asserts that the window list is empty and the weak Desktop handle expires. This pause is outside timed rendering. Normal shell switching never opens a second window. The [stress tests](performance.md) track entity identity, timer state and process counters separately. An expired Rust handle alone cannot establish the exact time the GPU released its private resources.

There is no evidence here of a persistent application leak, nor proof that one is impossible. The separate pass-three startup abort came from accessing component state before Root mounted. It had a different stack and a separate fix. Keep long-duration and live-engine stability qualification open.
