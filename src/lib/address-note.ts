/** Sentences for the translator that say how one person addresses another. They are plain notes, so they are kept and shared like all others. */

export interface Address {
  speaker: string;
  listener: string;
  /** What the listener is called. */
  call: string;
  /** What the speaker calls himself. May be empty: the translator rarely follows it. */
  self: string;
}

const tidy = (text: string) => text.normalize("NFC").replace(/["“”\n]/g, " ").trim().replace(/\s+/g, " ");
const beginning = (speaker: string, listener: string) => `${speaker} nói với ${listener}:`;

/** Null while something is missing. */
export function addressNote(address: Address): string | null {
  const [speaker, listener, call, self] = [address.speaker, address.listener, address.call, address.self].map(tidy);
  if (!speaker || !listener || !call) return null;
  return `${beginning(speaker, listener)} gọi ${listener} là "${call}"${self ? `, tự xưng "${self}"` : ""}.`;
}

/** Adds the sentence, or puts it in the place of what was said about the same two people. */
export function withAddress(notes: string, address: Address): string {
  const note = addressNote(address);
  if (!note) return notes;
  const start = beginning(tidy(address.speaker), tidy(address.listener)).toLowerCase();
  const lines = notes.trimEnd() === "" ? [] : notes.trimEnd().split("\n");
  const isSame = (line: string) => line.normalize("NFC").trim().toLowerCase().startsWith(start);
  const place = lines.findIndex(isSame);
  if (place < 0) return [...lines, note].join("\n");
  return lines.flatMap((line, index) => (index === place ? [note] : isSame(line) ? [] : [line])).join("\n");
}
