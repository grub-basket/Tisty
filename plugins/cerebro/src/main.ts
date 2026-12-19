import Graph from "graphology";
import forceAtlas2 from "graphology-layout-forceatlas2";
import Sigma from "sigma";
import type { Network, NeuronKind } from "tisty-api";
import { call } from "./bridge";

const SETTLING = 120;

// Until the host hands over Tisty's theme, each kind keeps a hue of its own that reads on light and dark.
const HUES: Record<NeuronKind, string> = {
  doc: "#4f7cc9",
  page: "#7a9bd8",
  task: "#d08a3c",
  tag: "#5aa27c",
  file: "#8c8c8c",
};

function seeded(at: number): [number, number] {
  const turn = at * 2.399963229728653;
  const far = Math.sqrt(at + 1);
  return [Math.cos(turn) * far, Math.sin(turn) * far];
}

export function graphOf(network: Network): Graph {
  const graph = new Graph({ multi: false, type: "undirected" });
  network.nodes.forEach((node, at) => {
    const [x, y] = seeded(at);
    graph.addNode(String(at), {
      x,
      y,
      size: node.kind === "tag" || node.kind === "file" ? 3 : 5,
      label: node.title,
      color: HUES[node.kind] ?? HUES.file,
    });
  });
  for (const [from, to] of network.edges) {
    const [a, b] = [String(from), String(to)];
    if (a !== b && graph.hasNode(a) && graph.hasNode(b) && !graph.hasEdge(a, b)) {
      graph.addEdge(a, b, { size: 1, color: "#9aa3ad55" });
    }
  }
  if (graph.order > 1) {
    forceAtlas2.assign(graph, {
      iterations: SETTLING,
      settings: forceAtlas2.inferSettings(graph),
    });
  }
  return graph;
}

async function draw(into: HTMLElement) {
  const network = await call("links.network", {});
  if (!network || network.nodes.length === 0) return;
  new Sigma(graphOf(network), into);
}

const into = document.getElementById("graph");
if (into) void draw(into).catch(() => undefined);
