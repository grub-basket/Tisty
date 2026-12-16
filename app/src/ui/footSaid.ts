import { useEffect, useMemo, useState } from "react";
import { roomy } from "../core";
import { fill } from "../locales";
import { MANY, weighed } from "../previews";

// The core weighs a document in UTF-8 bytes, so the foot does too, and encodes only once the words could reach the mark.
export const brimmingWeight = (body: string, ceiling: number): number | null => {
  if (ceiling <= 0 || body.length * 3 <= ceiling) return null;
  const weight = new TextEncoder().encode(body).length;
  return weight > ceiling ? weight : null;
};

export function useFootSaid(body: string, packed: number): string {
  const [ceiling, setCeiling] = useState(0);
  useEffect(() => {
    roomy()
      .then(setCeiling)
      .catch(() => {});
  }, []);
  return useMemo(() => {
    const weight = brimmingWeight(body, ceiling);
    if (weight !== null) return fill("docBrimming", weighed(weight));
    return packed > MANY ? fill("docCrowded", String(packed)) : "";
  }, [body, ceiling, packed]);
}
