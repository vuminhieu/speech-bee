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
import { confirmBeforeUpdate } from "@/lib/unsaved-text";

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
  /** The part of `error` that is about getting the new version of the app. */
  appError: string | null;
  lastCheck: number;
  /** Looks at the app and at the engine and models. */
  check: () => Promise<void>;
  /** Looks only for a new version of the app, and says what came of it. */
  checkApp: () => Promise<void>;
  /** The user has not closed the notice of the new version since the app started. */
  noticeOpen: boolean;
  openNotice: () => void;
  closeNotice: () => void;
  download: () => Promise<void>;
  restart: () => Promise<void>;
  installAi: () => Promise<void>;
  /** There is something to install. */
  waiting: boolean;
  /** The engine or a model is missing or outdated. */
  componentsWaiting: boolean;
}

/** New versions of the app, and the engine and models that go with the current one. */
export function useUpdates(autoCheck: boolean, onAiInstalled: () => void): Updates {
  const [appVersion, setAppVersion] = useState("");
  const [components, setComponents] = useState<AiComponent[] | null>(null);
  const [found, setFound] = useState<AppUpdate | null>(null);
  const [downloadedVersion, setDownloadedVersion] = useState<string | null>(null);
  const [task, setTask] = useState<UpdateTask | null>(null);
  const [error, setError] = useState<{ kind: UpdateTask["kind"]; message: string } | null>(null);
  const [noticeOpen, setNoticeOpen] = useState(false);
  /** For work that ends long after it began. */
  const noticeShown = useRef(false);
  /** The user looked for a new version, so a slow check from the start has nothing left to say. */
  const asked = useRef(false);

  const showNotice = (open: boolean) => {
    noticeShown.current = open;
    setNoticeOpen(open);
  };
  const [lastCheck, setLastCheck] = useStoredState("lastUpdateCheck", 0, isTime);

  const run = async (first: UpdateTask, work: () => Promise<void>, onError?: (message: string) => void) => {
    setTask(first);
    setError(null);
    try {
      await work();
    } catch (e) {
      setError({ kind: first.kind, message: errorMessage(e) });
      onError?.(errorMessage(e));
    } finally {
      setTask(null);
    }
  };

  const loadComponents = useCallback(async () => setComponents(await aiComponentStatus()), []);

  const lookForApp = async () => {
    const update = await checkAppUpdate();
    setFound(update);
    setLastCheck(Date.now());
    return update;
  };

  const check = () => {
    asked.current = true;
    return run({ kind: "check" }, () => Promise.all([lookForApp(), loadComponents()]).then(() => undefined));
  };

  const checkApp = () => {
    asked.current = true;
    return run(
      { kind: "check" },
      async () => {
        if (await lookForApp()) showNotice(true);
        else toast.success("Bạn đang dùng bản mới nhất.");
      },
      (message) => toast.error(message),
    );
  };

  const download = () =>
    run(
      { kind: "app", share: null },
      async () => {
        if (!found || !(await downloadAppUpdate((share) => setTask({ kind: "app", share })))) return;
        setDownloadedVersion(found.version);
        // A closed notice stays closed.
        if (!noticeShown.current) toast.success(`Đã tải xong Speech Bee ${found.version}`);
      },
      (message) => {
        if (!noticeShown.current) toast.error(message);
      },
    );

  const restart = async () => {
    if (!(await confirmBeforeUpdate())) return;
    await run({ kind: "restart" }, installAppUpdate);
  };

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
    loadComponents().catch((e: unknown) => setError({ kind: "ai", message: errorMessage(e) }));
    // Without a network this stays quiet: the user did not ask for it.
    if (autoCheck) {
      lookForApp().then(
        (update) => update && !asked.current && showNotice(true),
        () => undefined,
      );
    }
  });

  const componentsWaiting = components?.some((c) => c.state !== "ready") ?? false;
  return {
    appVersion,
    components,
    found,
    downloaded: found !== null && found.version === downloadedVersion,
    task,
    error: error?.message ?? null,
    appError: error?.kind === "app" || error?.kind === "restart" ? error.message : null,
    lastCheck,
    check,
    checkApp,
    noticeOpen,
    openNotice: () => showNotice(true),
    closeNotice: () => showNotice(false),
    download,
    restart,
    installAi,
    waiting: found !== null || componentsWaiting,
    componentsWaiting,
  };
}
