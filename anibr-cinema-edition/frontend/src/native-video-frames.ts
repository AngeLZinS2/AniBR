// WebView2, modern WKWebView (macOS 12.3+), and modern WebKitGTK support
// requestVideoFrameCallback natively. This lightweight fallback avoids the
// GPL-3.0 rvfc-polyfill package while keeping ASS subtitles working on older
// Linux WebKitGTK builds where requestVideoFrameCallback may be absent.
type VideoFrameCallback = (
  now: DOMHighResTimeStamp,
  metadata: {
    presentationTime: DOMHighResTimeStamp;
    expectedDisplayTime: DOMHighResTimeStamp;
    width: number;
    height: number;
    mediaTime: number;
    presentedFrames: number;
  }
) => void;

export function installVideoFrameFallback(proto?: Record<string, unknown>): boolean {
  const target =
    proto ??
    (typeof HTMLVideoElement !== 'undefined'
      ? (HTMLVideoElement.prototype as unknown as Record<string, unknown>)
      : undefined);
  if (!target || typeof target.requestVideoFrameCallback === 'function') {
    return false;
  }
  let frames = 0;
  const raf =
    typeof requestAnimationFrame === 'function'
      ? requestAnimationFrame
      : (fn: FrameRequestCallback) => setTimeout(() => fn(Date.now()), 16) as unknown as number;
  const caf =
    typeof cancelAnimationFrame === 'function'
      ? cancelAnimationFrame
      : (id: number) => clearTimeout(id);

  target.requestVideoFrameCallback = function (this: HTMLVideoElement, cb: VideoFrameCallback): number {
    return raf((now: number) => {
      frames += 1;
      cb(now, {
        presentationTime: now,
        expectedDisplayTime: now + 16.67,
        width: this.videoWidth || 0,
        height: this.videoHeight || 0,
        mediaTime: Number.isFinite(this.currentTime) ? this.currentTime : 0,
        presentedFrames: frames,
      });
    });
  };
  if (typeof target.cancelVideoFrameCallback !== 'function') {
    target.cancelVideoFrameCallback = function (handle: number): void {
      caf(handle);
    };
  }
  return true;
}

installVideoFrameFallback();
