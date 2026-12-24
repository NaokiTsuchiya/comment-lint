// eslint-disable-next-line no-console
console.log("start");

import { read } from "./read"; // side effects

/**
 * Reads the config.
 * @param path where the file is
 * @returns the parsed config
 */
export function load(path: string): Config | undefined {
  // do not cache the result: the file changes between runs
  const text = read(path);
  const retries = 3; // times
  const timeout = 1_000; // ms, and this note runs on for much longer than sixty characters
  const url = `https://example.com/${path}`; // base
  const tagged = sql`select 1`; // query
  const pattern = /\/\/ not a comment/; // regex
  /* istanbul ignore next */
  if (!text) {
    // the reason for the directive below must stay short
    // @ts-expect-error the type is narrowed above
    return undefined;
  }
  /*
   * A block comment
   * over several lines.
   */
  return JSON.parse(text) /* inline */ as Config;
}

/** @type {import("./types").Config} */
export const defaults = { retries: 3 };

// TODO(#12): do not remove before the migration
// TODO drop this
export type Config = {
  retries: number; // count
};
