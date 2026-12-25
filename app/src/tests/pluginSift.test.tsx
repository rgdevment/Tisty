import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { adopt, fill, t } from "../locales";
import { NOTHING_SOUGHT, type Sought } from "../plugins/sifting";
import PluginSift from "../ui/PluginSift";

const mount = (sought: Partial<Sought>, orders = false) => {
  const onSought = vi.fn();
  render(
    <PluginSift
      sought={{ ...NOTHING_SOUGHT, ...sought }}
      onSought={onSought}
      filed={[]}
      orders={orders}
    />,
  );
  return onSought;
};

beforeEach(() => adopt("en"));

describe("the button that holds a list to a category", () => {
  it("is not there while nothing has a category and there is no order to choose", () => {
    mount({});
    expect(screen.queryByRole("button")).toBeNull();
  });

  it("lets go of the category chosen once its last plugin is gone, with an order to choose or without", async () => {
    for (const orders of [false, true]) {
      document.body.replaceChildren();
      const onSought = mount({ category: "writing" }, orders);
      const said = t("pluginCategoryWriting");
      const name = orders ? fill("pluginsSiftNamed", said, t("pluginsByName")) : said;

      await userEvent.click(screen.getByRole("button", { name }));
      await userEvent.click(screen.getByRole("menuitem", { name: t("pluginsEveryCategory") }));

      expect(onSought).toHaveBeenCalledWith({ ...NOTHING_SOUGHT, category: null });
    }
  });
});
