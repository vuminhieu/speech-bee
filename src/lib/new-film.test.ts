import assert from "node:assert/strict";
import test from "node:test";
import { type EpisodeOf } from "./dubbing-api.ts";
import { finishedName, isFilm, knownFilmFor, missingEpisodes, NO_NAMES, newVideos, problemsOf, sorted, stopReason, withVideos } from "./new-film.ts";

const D = "D:\\Đường Về\\";
const files = (...names: string[]) => names.map((name) => `${D}${name}.mp4`);
const numbered = files("Tập 1", "Tập 2", "Tập 3");
const problems = (paths: string[], naming = withVideos(NO_NAMES, paths), taken: string[] = []) => [...problemsOf(paths, naming, taken).values()];

test("chosen episodes get their numbers and the film its name", () => {
  const naming = withVideos(NO_NAMES, numbered);
  assert.deepEqual([naming.film, ...numbered.map((path) => naming.episodes[path])], ["Đường Về", "1", "2", "3"]);
  assert.deepEqual(problems(numbered), []);
  assert.deepEqual(newVideos(numbered, naming), numbered.map((path, i) => ({ path, name: null, episode: `${i + 1}` })));
});

test("what was typed stays when videos are added or left out", () => {
  const more = [...numbered, ...files("Hậu trường")];
  const typed = { ...withVideos(NO_NAMES, numbered), film: "Về Nhà", filmTyped: true };
  typed.episodes = { ...typed.episodes, [numbered[0]]: "20" };
  const naming = withVideos(typed, more);
  assert.deepEqual([naming.film, ...more.map((path) => naming.episodes[path])], ["Về Nhà", "20", "2", "3", ""]);
  // Two titles alone would not tell the numbers any more.
  const titled = files("01 Mở đầu", "02 Gặp gỡ", "03 Chia tay");
  const left = withVideos(withVideos(NO_NAMES, titled), titled.slice(1));
  assert.deepEqual(titled.slice(1).map((path) => left.episodes[path]), ["2", "3"]);
});

test("an episode needs a number of its own", () => {
  const naming = withVideos(NO_NAMES, numbered);
  const typed = (...episodes: string[]) => ({ ...naming, episodes: Object.fromEntries(numbered.map((path, i) => [path, episodes[i]])) });
  assert.match(problems(numbered, typed("1", "", "3"))[0], /Chưa rõ/);
  assert.match(problems(numbered, typed("1", "hai", "3"))[0], /7-8/);
  assert.equal(problems(numbered, typed("1", "2-3", "3")).length, 2);
  assert.match(problems(numbered, typed("1", "2-3", "3"))[0], /Trùng/);
  assert.match(problems(numbered, naming, ["2-4"])[0], /đã có tập 2-4/);
  assert.match(problems(files("a", "b"))[0], /Chưa rõ/);
});

test("on their own videos need names that files can have", () => {
  const naming = { ...withVideos(NO_NAMES, numbered), asFilm: false, names: { [numbered[0]]: "Mở: đầu", [numbered[1]]: "???" } };
  assert.deepEqual([...problemsOf(numbered, naming, []).keys()], [numbered[1]]);
  assert.deepEqual(newVideos(numbered.slice(0, 1), naming), [{ path: numbered[0], name: "Mở: đầu", episode: null }]);
});

test("missing episodes are told, but not those before the first", () => {
  assert.deepEqual(missingEpisodes(["20", "21", "24", "26-27", "22.5"]), [22, 23, 25]);
  assert.deepEqual(missingEpisodes(["3"]), []);
  assert.deepEqual(missingEpisodes([]), []);
});

test("episodes are listed by number, unclear ones last", () => {
  const paths = files("b", "Tập 10", "Tập 2", "a");
  assert.deepEqual(sorted(paths, withVideos(NO_NAMES, paths)), files("Tập 2", "Tập 10", "a", "b"));
});

test("the name of the finished file is known before", () => {
  assert.equal(finishedName("Hố đen: là gì?", "D:\\a.mp4", "both"), "Hố đen là gì (tiếng Việt).mp4");
  assert.equal(finishedName("a", "D:\\a.m4v", "subtitles"), "a (vietsub).mp4");
  assert.equal(finishedName("a", "D:\\a.WEBM", "voice"), "a (lồng tiếng).mkv");
  assert.equal(finishedName(null, "D:\\Phim  lạ .v2.mov", "both"), "Phim  lạ .v2 (tiếng Việt).mov");
  assert.equal(finishedName("???", "D:\\a.mp4", "both"), null);
});

const film = (id: string, name: string) => ({ id, name });
const episode = (path: string, id: string) => ({ video: path, film: { id, name: "", episode: "1" } satisfies EpisodeOf });

test("later episodes are known by their folder or the name of the film", () => {
  const films = [film("a", "Đường Về Nhà"), film("b", "Trường An")];
  const list = [episode("d:\\ĐƯỜNG VỀ\\tập 1.mp4", "a"), { video: "D:\\Khác\\x.mp4", film: null }];
  const known = (paths: string[], name: string) => knownFilmFor(paths, name, films, list)?.id;
  assert.equal(known(numbered, "Đường Về"), "a");
  assert.equal(known(["D:\\Tải\\5.mp4"], "  trường  an "), "b");
  assert.equal(known(["D:\\Khác\\y.mp4"], "y"), undefined);
  // From several folders nothing is sure.
  assert.equal(known([...numbered, "D:\\Khác\\y.mp4"], ""), undefined);
});

test("the button tells what is still missing", () => {
  const naming = withVideos(NO_NAMES, numbered);
  assert.ok(isFilm(numbered, naming) && !isFilm(numbered.slice(1, 2), naming) && isFilm(numbered.slice(1, 2), { ...naming, known: "a" }));
  assert.equal(stopReason(numbered, naming, []), null);
  assert.match(stopReason(numbered, { ...naming, film: " " }, []) ?? "", /tên cho phim/);
  assert.match(stopReason(numbered, { ...naming, film: "?" }, []) ?? "", /tên tệp/);
  assert.match(stopReason(numbered, { ...naming, episodes: {} }, []) ?? "", /3 video/);
});
