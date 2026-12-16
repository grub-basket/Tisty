const SAID = /^([1-9]\d*)\/([1-9]\d*)$/;

export const shardAsked = (argv) => {
  const at = argv.indexOf("--shard");
  if (at < 0) return null;
  const said = argv[at + 1];
  const parts = SAID.exec(said ?? "");
  if (!parts) throw new Error(`--shard takes the slice and the count, as 2/4, not ${said ?? "nothing"}`);
  const index = Number(parts[1]);
  const total = Number(parts[2]);
  if (index > total) throw new Error(`--shard ${said} asks for a slice past the last of ${total}`);
  return { index, total };
};

// Contiguous slices keep the bank's order, so each case keeps the neighbour it has in a whole run.
export const shardOf = (list, { index, total }) => {
  const from = Math.floor(((index - 1) * list.length) / total);
  const to = Math.floor((index * list.length) / total);
  return { from, to, cases: list.slice(from, to) };
};
