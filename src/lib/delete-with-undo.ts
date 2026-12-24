import { toast } from "sonner";
import { errorMessage } from "@/lib/format";
import type { Deleting } from "@/lib/saved-api";

/** Longer than other messages, because afterwards it is gone for good. */
const UNDO_MS = 8000;

/** Deletes one item for good once its message is gone, unless the user takes it back. */
export async function deleteWithUndo(id: string, message: string, deleting: Deleting, changed: () => void) {
  const attempt = async (work: Promise<void>) => {
    try {
      await work;
    } catch (e) {
      toast.error(errorMessage(e));
    }
    changed();
  };
  let undone = false;
  const undo = () => {
    undone = true;
    void attempt(deleting.restore([id]));
  };
  // Should this never run, the next start of the app finishes it.
  const purge = () => {
    if (!undone) void deleting.purge([id]).catch(() => {});
  };
  await attempt(
    deleting.delete([id]).then(() => {
      toast(message, { duration: UNDO_MS, action: { label: "Hoàn tác", onClick: undo }, onAutoClose: purge, onDismiss: purge });
    }),
  );
}
