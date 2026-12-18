import { taskAddress } from "./api/tasks";
import { copied, docAddress, docPlain, docRead } from "./core";
import { taskLink } from "./markdown";
import { settled } from "./saving";
import { copiedFaces } from "./ui/copying";

const taken = async (text: string): Promise<void> => {
  try {
    await copied(text);
  } catch {
    throw { code: "noClipboard" };
  }
};

export const asPlain = async (file: string): Promise<void> => {
  await settled();
  await taken(await docPlain(await docRead(file)));
};

export const asLink = async (file: string): Promise<void> => taken(await docAddress(file));

// Another app takes the address that opens Tisty on the task; a page of Tisty takes a link named after it.
export const asTaskLink = async (id: string, title: string): Promise<void> => {
  const address = taskAddress(id);
  const anchor = document.createElement("a");
  anchor.setAttribute("href", address);
  anchor.textContent = title;
  try {
    await copiedFaces({ tisty: taskLink(id, title), html: anchor.outerHTML, plain: address });
  } catch {
    throw { code: "noClipboard" };
  }
};
