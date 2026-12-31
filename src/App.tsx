import { useEffect } from "react";
import { commands, events } from "./bindings";
import { useAppStore } from "./store/appStore";

export function App() {
  const status = useAppStore((state) => state.status);
  const coreVersion = useAppStore((state) => state.coreVersion);
  const setReady = useAppStore((state) => state.setReady);
  const setError = useAppStore((state) => state.setError);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;

    void events.appReady
      .listen((event) => {
        if (active) setReady(event.payload.core_version);
      })
      .then((dispose) => {
        if (active) unlisten = dispose;
        else dispose();
      })
      .catch(() => {
        // The command below reports shell connectivity errors.
      });

    commands
      .coreInfo()
      .then((info) => {
        if (active) setReady(info.version);
      })
      .catch(() => {
        if (active) setError();
      });

    return () => {
      active = false;
      unlisten?.();
    };
  }, [setReady, setError]);

  return (
    <main className="shell">
      <h1 className="title">NoteGo</h1>
      <p className="status" data-status={status}>
        {status === "booting" && "正在启动…"}
        {status === "ready" && `骨架已就绪 · notego-core v${coreVersion ?? ""}`}
        {status === "error" && "无法连接后端核心"}
      </p>
    </main>
  );
}
