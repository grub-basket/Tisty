import { useSyncExternalStore } from "react";
import { onTongue, tongueNow } from "./locales";

export const useTongue = (): string => useSyncExternalStore(onTongue, tongueNow);
