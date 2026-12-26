/** Typed wrappers around the Rust commands in `src-tauri/src/dubbing/film_commands.rs`. */
import { invoke } from "@tauri-apps/api/core";
import type { DeletedVideos, Dubbing, DubbingLanguage, DubbingSettings } from "@/lib/dubbing-api";

export interface Film {
  id: string;
  name: string;
  language: DubbingLanguage;
  /** What new episodes start with. Null when it could not be read. */
  settings: DubbingSettings | null;
  /** How many digits the numbers of its episodes have. */
  digits: number;
  /** Where its videos go. It is only made when the first one is written. */
  folder: string;
}

/** The newest comes first. Films without any episode left are there too. */
export const listFilms = () => invoke<Film[]>("list_films");
/** Videos that are written from then on have the name too. */
export const renameFilm = (id: string, name: string) => invoke<Film>("rename_dubbing_film", { id, name });
/** For videos that are written from then on. */
export const changeFilmFolder = (id: string, folder: string) => invoke<Film>("change_film_folder", { id, folder });
/** Only for episodes that are added later. */
export const changeFilmSettings = (id: string, settings: DubbingSettings) => invoke<void>("change_film_settings", { id, settings });
/** How many episodes that are not approved would change if they got the names and notes of the film. */
export const countWithoutFilmNames = (id: string) => invoke<number>("count_without_film_names", { id });
export const shareFilmNames = (id: string) => invoke<void>("share_film_names", { id });
/** Fails when the film has that episode already. */
export const setEpisode = (id: string, episode: string) => invoke<Dubbing>("set_dubbing_episode", { id, episode });
/** The episodes stay, each on its own. Fails while one of them is worked on, like deleting. */
export const ungroupFilm = (id: string) => invoke<void>("ungroup_film", { id });
/** Never the original videos. */
export const deleteFilm = (id: string, withVideos: boolean) => invoke<DeletedVideos>("delete_dubbing_film", { id, withVideos });
export const showFilmFolder = (id: string) => invoke<void>("show_film_folder", { id });
