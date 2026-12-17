import type { Task } from "../core";
import { stamped } from "../format";
import { fill, t } from "../locales";
import { useNoon } from "../today";
import { clientNamed, signedBy } from "../who";

export function spokenLabel(task: Task): string {
  const bits = [task.title];
  if (task.status !== "open") bits.push(t(task.status));
  const filedBy = signedBy(task.created_by, task.created_via);
  if (filedBy) bits.push(filedBy);
  if (task.resolved) bits.push(saidBy(task));
  return bits.join(" — ");
}

export function saidBy(task: Task, naming = true): string {
  const named = naming && task.resolved ? clientNamed(task.resolved.via) : undefined;
  if (task.resolved?.drop && task.status === "open") {
    return named ? fill("agentNamedSaidNotDoing", named) : t("agentSaidNotDoing");
  }
  if (task.resolved?.drop) {
    return named ? fill("agentNamedSettledNotDoing", named) : t("agentSettledNotDoing");
  }
  if (named) return fill("agentNamedSaidDone", named);
  return task.status === "open" ? t("agentSaidDone") : t("agentSettled");
}

export function Pip({ task }: { task: Task }) {
  const now = useNoon();
  if (!task.resolved) return null;
  return (
    <span
      aria-hidden="true"
      className="h-1.5 w-1.5 rounded-full bg-hue-teal"
      title={saidWhen(task, now)}
    />
  );
}

export function Lozenge({ task }: { task: Task }) {
  if (!task.resolved) return null;
  return (
    <span aria-hidden="true" className="text-hue-teal" title={saidBy(task)}>
      ◆
    </span>
  );
}

export function saidWhen(task: Task, now = new Date()): string | undefined {
  if (!task.resolved) return undefined;
  const when = stamped(task.resolved.at, now);
  return fill(task.resolved.drop ? "agentSaidNotDoingWhen" : "agentSaidWhen", when);
}
