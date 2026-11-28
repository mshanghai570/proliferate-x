// @vitest-environment jsdom
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { ProliferateLivingMark } from "#product/components/brand/ProliferateLivingMark";
import { ProliferateXMark } from "#product/components/brand/ProliferateXMark";

afterEach(() => {
  cleanup();
});

describe("Proliferate X brand mark", () => {
  it("uses the supplied product icon asset", () => {
    const { container } = render(<ProliferateXMark className="icon-display" />);
    const image = container.querySelector("img");

    expect(image).toBeTruthy();
    expect(image?.getAttribute("src")).toContain("proliferate-x-icon");
    expect(image?.getAttribute("alt")).toBe("");
    expect(image?.className).toContain("icon-display");
  });

  it("uses the same asset for the pre-app living mark", () => {
    const { container } = render(
      <ProliferateLivingMark testIds={{ iconLayer: "brand-icon-layer" }} />,
    );
    const image = container
      .querySelector('[data-testid="brand-icon-layer"]')
      ?.querySelector("img");

    expect(image?.getAttribute("src")).toContain("proliferate-x-icon");
  });
});
