import { act, render } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { stored, useStored } from "../stored";

const store = stored("stored-test", (said) => (typeof said.n === "number" ? said.n : 0));

beforeEach(() => {
  localStorage.clear();
  store.put(0);
});

const Reader = () => <p>{useStored(store)}</p>;

describe("reading a stored value in a component", () => {
  it("draws again when the store is put", () => {
    const { container } = render(<Reader />);
    expect(container.textContent).toBe("0");

    act(() => {
      store.put(7);
    });

    expect(container.textContent).toBe("7");
  });

  it("draws again when another window changes the kept value", () => {
    const { container } = render(<Reader />);

    act(() => {
      localStorage.setItem("stored-test", JSON.stringify({ n: 4 }));
      window.dispatchEvent(new StorageEvent("storage", { key: "stored-test" }));
    });

    expect(container.textContent).toBe("4");
  });
});
