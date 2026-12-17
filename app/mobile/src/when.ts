import type { Task } from "./bridge";

type Spec = NonNullable<Task["date"]>;

const DAY = 86_400_000;

// A day without a time is the same calendar day everywhere, so its offset must not move it.
export const civilOf = (spec: Spec): Date => {
  if (spec.has_time) return new Date(spec.at);
  const [year, month, day] = spec.at.slice(0, 10).split("-").map(Number);
  return new Date(year, month - 1, day);
};

export const midnight = (at: Date): number =>
  new Date(at.getFullYear(), at.getMonth(), at.getDate()).getTime();

export const daysFrom = (now: Date, at: Date): number =>
  Math.round((midnight(at) - midnight(now)) / DAY);

const upper = (said: string): string => said.charAt(0).toLocaleUpperCase() + said.slice(1);

const unpunctuated = (said: string): string => said.replace(/\.|,/g, "");

const relative = (locale: string, days: number): string | null =>
  Math.abs(days) > 1
    ? null
    : upper(new Intl.RelativeTimeFormat(locale, { numeric: "auto" }).format(days, "day"));

export const clock = (locale: string, at: Date): string =>
  new Intl.DateTimeFormat(locale, { hour: "2-digit", minute: "2-digit" }).format(at);

const shortDay = (locale: string, at: Date, now: Date): string => {
  const far = Math.abs(daysFrom(now, at)) > 6;
  const shape: Intl.DateTimeFormatOptions = far
    ? { day: "numeric", month: "short" }
    : { weekday: "short", day: "numeric" };
  return upper(unpunctuated(new Intl.DateTimeFormat(locale, shape).format(at)));
};

export const whenOf = (locale: string, spec: Spec, now: Date): string => {
  const at = civilOf(spec);
  const days = daysFrom(now, at);
  if (days === 0) return spec.has_time ? clock(locale, at) : (relative(locale, 0) ?? "");
  const word = relative(locale, days) ?? shortDay(locale, at, now);
  return spec.has_time ? `${word}, ${clock(locale, at)}` : word;
};

export const dayOf = (locale: string, spec: Spec, now: Date): string => {
  const at = civilOf(spec);
  const days = daysFrom(now, at);
  const shape: Intl.DateTimeFormatOptions = { weekday: "long", day: "numeric" };
  if (Math.abs(days) > 6) shape.month = "long";
  const named = unpunctuated(new Intl.DateTimeFormat(locale, shape).format(at));
  const near = relative(locale, days);
  const said = near ? `${near}, ${named}` : upper(named);
  return spec.has_time ? `${said} · ${clock(locale, at)}` : said;
};

export const todayLine = (locale: string, now: Date): string =>
  upper(
    unpunctuated(
      new Intl.DateTimeFormat(locale, { weekday: "long", day: "numeric", month: "long" }).format(
        now,
      ),
    ),
  );

export const ringOf = (task: Task): Spec | undefined => task.reminders?.[0] ?? task.date;

export const weighed = (locale: string, bytes: number): string => {
  const units = ["B", "kB", "MB", "GB"];
  let left = bytes;
  let step = 0;
  while (left >= 1000 && step < units.length - 1) {
    left /= 1000;
    step += 1;
  }
  const number = new Intl.NumberFormat(locale, { maximumFractionDigits: step === 0 ? 0 : 1 });
  return `${number.format(left)} ${units[step]}`;
};
