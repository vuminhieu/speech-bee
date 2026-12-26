import assert from "node:assert/strict";
import { test } from "node:test";
import { missingLibraries, readLibrary } from "./windows-libraries.mjs";

/** A 64-bit Windows library with nothing but its tables. Functions given as numbers have no name. */
function library({ needs = {}, late = {}, offers = [] } = {}) {
  const data = Buffer.alloc(8192);
  const START = 0x1000; // Address of the only section, which begins at 512 in the file.
  let end = 512;
  const take = (size) => {
    const at = end;
    end += Math.ceil(size / 8) * 8;
    return at;
  };
  const address = (offset) => offset - 512 + START;
  const text = (value, before = 0) => {
    const at = take(before + value.length + 1);
    data.write(value, at + before, "latin1");
    return address(at);
  };
  data.writeUInt32LE(64, 60);
  data.write("PE\0\0", 64, "latin1");
  data.writeUInt16LE(1, 70);
  data.writeUInt16LE(240, 84);
  data.writeUInt16LE(0x20b, 88);
  data.writeUInt32LE(16, 88 + 108);
  for (const [offset, value] of [[12, START], [16, 8192 - 512], [20, 512]]) data.writeUInt32LE(value, 88 + 240 + offset);
  const setTable = (index, offset) => data.writeUInt32LE(address(offset), 88 + 112 + 8 * index);
  const imports = (index, wanted, size, nameAt, listAt) => {
    const at = take(size * (Object.keys(wanted).length + 1));
    setTable(index, at);
    Object.entries(wanted).forEach(([name, functions], i) => {
      const list = take(8 * (functions.length + 1));
      data.writeUInt32LE(text(name), at + size * i + nameAt);
      data.writeUInt32LE(address(list), at + size * i + listAt);
      functions.forEach((wanted, j) => data.writeBigUInt64LE(typeof wanted === "number" ? (1n << 63n) | BigInt(wanted) : BigInt(text(wanted, 2)), list + 8 * j));
    });
  };
  imports(1, needs, 20, 12, 0);
  imports(13, late, 32, 4, 16);
  const [table, names] = [take(40), take(4 * offers.length)];
  setTable(0, table);
  for (const [offset, value] of [[16, 1], [20, offers.length], [24, offers.length], [32, address(names)]]) data.writeUInt32LE(value, table + offset);
  offers.forEach((name, i) => data.writeUInt32LE(text(name), names + 4 * i));
  return data;
}

test("the libraries and functions of a program are read", () => {
  const { needs, offers } = readLibrary(library({ needs: { "KERNEL32.dll": ["ReadFile", 7] }, late: { "b.dll": ["later"] }, offers: ["one", "two"] }));
  assert.deepEqual(needs, { "kernel32.dll": ["ReadFile", "#7"], "b.dll": ["later"] });
  assert.deepEqual([...offers].sort(), ["#1", "#2", "one", "two"]);
});

test("what Windows and the graphics driver bring is not missing", () => {
  const needs = { "KERNEL32.dll": ["ReadFile"], "api-ms-win-crt-heap-l1-1-0.dll": ["free"], "vulkan-1.dll": ["vkCreateInstance"] };
  assert.deepEqual(missingLibraries({ "app.exe": library({ needs }) }), []);
});

test("a library nobody ships is named, also when it is only loaded later", () => {
  const files = { "app.exe": library({ needs: { "VCRUNTIME140.dll": ["memcpy"] }, late: { "msvcp140_2.dll": ["x"] } }) };
  assert.deepEqual(missingLibraries(files), ["app.exe cần vcruntime140.dll", "app.exe cần msvcp140_2.dll"]);
});

test("a shipped library must have every function", () => {
  const program = library({ needs: { "VCRUNTIME140.dll": ["memcpy", "brandNew"] } });
  assert.deepEqual(missingLibraries({ "app.exe": program, "vcruntime140.dll": library({ offers: ["memcpy", "brandNew"] }) }), []);
  assert.match(missingLibraries({ "app.exe": program, "vcruntime140.dll": library({ offers: ["memcpy"] }) })[0], /app\.exe cần vcruntime140\.dll bản mới hơn, có hàm brandNew/);
});

test("other files are refused", () => {
  assert.throws(() => readLibrary(Buffer.from("text")), /không phải chương trình Windows/);
});
