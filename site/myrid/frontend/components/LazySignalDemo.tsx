import {
  mount,
  onCleanup,
  type MountedApplication,
} from "@myrid/runtime";

type SignalDemoModule = typeof import("./SignalDemo");

export function LazySignalDemo(): HTMLDivElement {
  const host = document.createElement("div");
  host.className = "demo-mount";

  let observer: IntersectionObserver | undefined;
  let application: MountedApplication | undefined;
  let modulePromise: Promise<SignalDemoModule> | undefined;
  let visible = false;
  let disposed = false;

  const loadDemo = async (): Promise<void> => {
    if (!visible || disposed || application) return;

    try {
      modulePromise ??= import("./SignalDemo");
      const module = await modulePromise;
      if (disposed || !visible || application) return;
      application = mount(module.SignalDemo, host);
    } catch {
      modulePromise = undefined;
      if (!disposed) {
        host.textContent = "The interactive demo could not be loaded. The rest of the page is still available.";
      }
    }
  };

  if (typeof IntersectionObserver === "undefined") {
    visible = true;
    void loadDemo();
  } else {
    observer = new IntersectionObserver((entries) => {
      const entry = entries[0];
      if (!entry) return;

      visible = entry.isIntersecting;
      if (visible) {
        void loadDemo();
      } else {
        application?.dispose();
        application = undefined;
      }
    }, { rootMargin: "240px 0px" });

    observer.observe(host);
  }

  onCleanup(() => {
    disposed = true;
    observer?.disconnect();
    application?.dispose();
    application = undefined;
  });

  return host;
}
