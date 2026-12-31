import { beforeEach, describe, expect, it } from "vitest";
import { useAppStore } from "./appStore";

describe("appStore", () => {
  beforeEach(() => {
    useAppStore.getState().reset();
  });

  it("starts in the booting state", () => {
    const state = useAppStore.getState();
    expect(state.status).toBe("booting");
    expect(state.coreVersion).toBeNull();
  });

  it("records the core version when the shell responds", () => {
    useAppStore.getState().setReady("0.1.0");
    expect(useAppStore.getState()).toMatchObject({ status: "ready", coreVersion: "0.1.0" });
  });

  it("reports an error without clearing the last core version", () => {
    useAppStore.getState().setReady("0.1.0");
    useAppStore.getState().setError();
    expect(useAppStore.getState()).toMatchObject({ status: "error", coreVersion: "0.1.0" });
  });
});
