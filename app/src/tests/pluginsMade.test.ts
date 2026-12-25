import { beforeEach, describe, expect, it } from "vitest";
import { adopt } from "../locales";
import { madeBy } from "../plugins/keeping";

describe("who made a plugin", () => {
  beforeEach(() => adopt("en"));

  it("is the account it was published from, with the name its author gives beside it", () => {
    const made = { official: false, author: "Ana Rojas", account: "ana-gh" };
    expect(madeBy(made)).toBe("By ana-gh · goes by Ana Rojas");
    adopt("es");
    expect(madeBy(made)).toBe("De ana-gh · se presenta como Ana Rojas");
  });

  it("says the account once when both are the same", () => {
    expect(madeBy({ official: false, author: "Ana", account: "ana" })).toBe("By ana");
  });

  it("never passes the name its author gives for the account, when that is not known", () => {
    expect(madeBy({ official: false, author: "Tisty", account: null })).toBe("Goes by Tisty");
  });

  it("is told plainly for one of Tisty's own", () => {
    expect(madeBy({ official: true, author: "Mario Hidalgo" })).toBe("By Mario Hidalgo");
  });
});
