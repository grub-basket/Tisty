import { finished } from "tisty-editor/read";
import { finishingAnswered, finishingAsked } from "./api/app";

export const finishWhatIsAsked = async (): Promise<void> => {
  try {
    const asked = await finishingAsked();
    const answers = [];
    for (const { name, html } of asked) answers.push({ name, ...(await finished(html)) });
    await finishingAnswered(answers);
  } catch {
    await finishingAnswered(null);
  }
};
