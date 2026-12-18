import type { CalendarChoice } from "./api/tasks";
import type { t } from "./locales";

export {
  type CalendarChoice,
  type IcsBrought,
  type IcsFound,
  type IcsOdd,
  icsRead,
  icsTake,
  icsWaiting,
  keepCalendar,
  saveToCalendar,
} from "./api/tasks";

export interface Offered {
  choice: CalendarChoice;
  label: Parameters<typeof t>[0];
  away?: boolean;
}

export const offered = (appleCalendar: boolean): Offered[] => [
  { choice: "google", label: "calendarGoogle" },
  { choice: "outlook", label: "calendarOutlook" },
  { choice: "outlook-work", label: "calendarOutlookWork" },
  appleCalendar
    ? { choice: "apple", label: "calendarApple" }
    : { choice: "apple", label: "calendarAppleAway", away: true },
];
