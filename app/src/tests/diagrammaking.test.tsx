import { readFileSync } from "node:fs";
import { fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { t } from "../locales";
import DiagramMaking from "../ui/DiagramMaking";
import { newDiagram } from "./diagramsOpen";

const opened = () => {
  const heard = { make: vi.fn(), close: vi.fn() };
  render(<DiagramMaking create={newDiagram.item} onMake={heard.make} onClose={heard.close} />);
  return { ...heard, field: screen.getByLabelText(t("pluginCreateName")) as HTMLInputElement };
};

describe("naming a new diagram", () => {
  it("names it after its kind until the person writes a name of their own", async () => {
    const { make, field } = opened();
    expect(field.value).toBe("Freeform diagram");

    await userEvent.click(screen.getByLabelText("Database schema"));
    expect(field.value).toBe("Database schema");

    await userEvent.clear(field);
    await userEvent.type(field, "Ventas");
    await userEvent.click(screen.getByLabelText("Mind map"));
    expect(field.value).toBe("Ventas");

    fireEvent.keyDown(field, { key: "Enter" });
    expect(make).toHaveBeenCalledWith("Ventas", "mindmap");
  });

  it("chooses a kind by its words too", async () => {
    const { field } = opened();
    field.focus();

    await userEvent.click(screen.getByText("Mind map"));

    expect((screen.getByLabelText("Mind map") as HTMLInputElement).checked).toBe(true);
    expect(field.value).toBe("Mind map");
  });

  it("keeps a label's words unselectable, since Chromium ignores a press on them while text is selected", () => {
    const styles = readFileSync("src/index.css", "utf8");
    expect(styles.replace(/\s+/g, " ")).toContain(
      'label:has(input[type="radio"], input[type="checkbox"]), label[for] { user-select: none; }',
    );
  });

  it("makes nothing without a name, and closes when asked", async () => {
    const { make, close, field } = opened();
    await userEvent.clear(field);

    await userEvent.click(screen.getByRole("button", { name: t("create") }));
    await userEvent.click(screen.getByRole("button", { name: t("cancel") }));

    expect(make).not.toHaveBeenCalled();
    expect(close).toHaveBeenCalled();
  });
});
