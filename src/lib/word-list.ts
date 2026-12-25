/** The table of how words are read. The rules themselves are in `src-tauri/src/pronunciation/mod.rs`. */
export interface Word {
  id: string;
  /** One or more spellings with commas between them. */
  written: string;
  spoken: string;
  /** `spoken` is read by the rules of English. */
  english: boolean;
  enabled: boolean;
  /** Comes with the app. */
  builtIn: boolean;
  /** Comes with the app, but the user changed it. */
  changed: boolean;
}

const plain = (text: string) => text.normalize("NFD").replace(/\p{M}/gu, "").replace(/đ/gi, "d").toLowerCase();

export function findWords(words: Word[], search: string): Word[] {
  const wanted = plain(search.trim());
  return words.filter((word) => plain(word.written).includes(wanted) || plain(word.spoken).includes(wanted));
}

const spellings = (written: string) => written.split(",").map((spelling) => spelling.normalize("NFC").trim().replace(/\s+/g, " "));

/** Another line that already has one of the spellings. */
export function takenBy(words: Word[], written: string, id: string | null): Word | undefined {
  const wanted = spellings(written).filter(Boolean);
  return words.find((word) => word.id !== id && spellings(word.written).some((spelling) => wanted.includes(spelling)));
}
