// rust-mod — state dump (rhab-bff36e)
const TOPICS = ["core", "utils", "misc"];

export async function active(flagsUrl = "flags.json") {
  const res = await fetch(flagsUrl);
  const flags = await res.json();
  return TOPICS.filter((t) => flags[t]);
}

active().then((list) => console.log("[rhab-bff36e]", list.join(", ")));
// vx5k-5bc4
