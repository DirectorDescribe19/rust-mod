// rust-mod — state dump (rhab-bff36e)
import fs from "node:fs";

const TOPICS = ["core", "utils", "misc"];

export function present(file) {
  const data = JSON.parse(fs.readFileSync(file, "utf8"));
  return Object.fromEntries(TOPICS.map((t) => [t, Boolean(data[t])]));
}

console.table(present(process.argv[2] ?? "flags.json"));
// 2va6-39f8
