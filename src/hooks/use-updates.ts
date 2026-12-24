import { getVersion } from "@tauri-apps/api/app";
import { useCallback, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { useStoredState } from "@/hooks/use-stored-state";
import {
  type AiComponent,
  type AppUpdate,
  aiComponentStatus,
  checkAppUpdate,
  downloadAppUpdate,
  installAiComponents,
  installAppUpdate,
  type InstallProgress,
} from "@/lib/api";
import { errorMessage } from "@/lib/format";

const CHECK_EVERY_MS = 24 * 60 * 60 * 1000;

const isBoolean = (value: unknown): value is boolean => typeof value === "boolean";
const isTime = (value: unknown): value is number => typeof value === "number" && value <= Date.now();

export type UpdateTask =
  | { kind: "check" }
  /** Share is null until the size is known. */
  | { kind: "app"; share: number | null }
  | { kind: "restart" }
  | { kind: "ai"; progress: InstallProgress };

export interface Updates {
  appVersion: string;
  components: AiComponent[] | null;
  found: AppUpdate | null;
  /** The new version is downloaded and only needs a restart. */
  downloaded: boolean;
  task: UpdateTask | null;
  error: string | null;
  lastCheck: number;
  autoCheck: boolean;
  setAutoCheck: (on: boolean) => void;
  check: () => Promise<void>;
  download: () => Promise<void>;
  restart: () => Promise<void>;
  installAi: () => Promise<void>;
  /** There is something to install. */
  waiting: boolean;
}

/** New versions of the app, and the engine and models that go with the current one. */
export function useUpdates(onAiInstalled: () => void): Updates {
  const [appVersion, setAppVersion] = useState("");
  const [components, setComponents] = useState<AiComponent[] | null>(null);
  const [found, setFound] = useState<AppUpdate | null>(null);
  const [downloaded, setDownloaded] = useState(false);
  const [task, setTask] = useState<UpdateTask | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [autoCheck, setAutoCheck] = useStoredState("autoUpdateCheck", true, isBoolean);
  const [lastCheck, setLastCheck] = useStoredState("lastUpdateCheck", 0, isTime);

  const run = async (first: UpdateTask, work: () => Promise<void>) => {
    setTask(first);
    setError(null);
    try {
      await work();
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setTask(null);
    }
  };

  const loadComponents = useCallback(async () => setComponents(await aiComponentStatus()), []);

  const lookForApp = async () => {
    const update = await checkAppUpdate();
    if (update?.version !== found?.version) setDownloaded(false);
    setFound(update);
    setLastCheck(Date.now());
  };

  const check = () => run({ kind: "check" }, () => Promise.all([lookForApp(), loadComponents()]).then(() => undefined));

  const download = () =>
    run({ kind: "app", share: null }, async () => {
      setDownloaded(await downloadAppUpdate((share) => setTask({ kind: "app", share })));
    });

  const restart = () => run({ kind: "restart" }, installAppUpdate);

  const installAi = () =>
    run({ kind: "ai", progress: { stage: "download", share: 0 } }, async () => {
      try {
        if (await installAiComponents((progress) => setTask({ kind: "ai", progress }))) {
          toast.success("Bộ đọc và mô hình đã sẵn sàng");
          onAiInstalled();
        }
      } finally {
        await loadComponents();
      }
    });

  const started = useRef(false);
  useEffect(() => {
    if (started.current) return;
    started.current = true;
    void getVersion().then(setAppVersion);
    loadComponents().catch((e: unknown) => setError(errorMessage(e)));
    // Without a network this stays quiet: the user did not ask for it.
    if (autoCheck && Date.now() - lastCheck > CHECK_EVERY_MS) lookForApp().catch(() => undefined);
  });

  const waiting = found !== null || (components?.some((c) => c.state !== "ready") ?? false);
  return { appVersion, components, found, downloaded, task, error, lastCheck, autoCheck, setAutoCheck, check, download, restart, installAi, waiting };
}
