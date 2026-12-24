import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { asking } from "../../src/core/asking.ts";

const settled = () => new Promise<void>((done) => setImmediate(done));

function held() {
  const asked: string[] = [];
  const pending: ((answer: string) => void)[] = [];
  let told = 0;
  const all = asking(
    (what: string) => {
      asked.push(what);
      return new Promise<string>((done) => pending.push(done));
    },
    () => {
      told += 1;
    },
  );
  const answer = async (at: number, said: string) => {
    pending[at]?.(said);
    await settled();
  };
  return { all, asked, answer, told: () => told };
}

const now = (since: string, answer: string) => ({ since, answer, isNow: true });
const waiting = (since: string, answer: string | null) => ({ since, answer, isNow: false });

describe("what is asked once and kept", () => {
  it("is asked once while what it is about is the same", async () => {
    const { all, asked, answer, told } = held();
    all.want("a", "1", "first");
    all.want("a", "1", "again");
    assert.deepEqual(all.of("a"), waiting("1", null));
    await answer(0, "one");
    all.want("a", "1", "once more");
    assert.deepEqual(asked, ["first"]);
    assert.deepEqual(all.of("a"), now("1", "one"));
    assert.equal(told(), 1);
  });

  it("keeps the earlier answer until the new one comes", async () => {
    const { all, answer } = held();
    all.want("a", "1", "first");
    await answer(0, "one");
    all.want("a", "2", "second");
    assert.deepEqual(all.of("a"), waiting("2", "one"));
    await answer(1, "two");
    assert.deepEqual(all.of("a"), now("2", "two"));
  });

  it("drops an older answer that comes while the newer is on its way", async () => {
    const { all, answer, told } = held();
    all.want("a", "1", "first");
    all.want("a", "2", "second");
    await answer(0, "one");
    assert.deepEqual(all.of("a"), waiting("2", null));
    assert.equal(told(), 0);
    await answer(1, "two");
    assert.deepEqual(all.of("a"), now("2", "two"));
  });

  it("never puts a late answer over a newer one", async () => {
    const { all, answer, told } = held();
    all.want("a", "1", "first");
    all.want("a", "2", "second");
    await answer(1, "two");
    await answer(0, "one");
    assert.deepEqual(all.of("a"), now("2", "two"));
    assert.equal(told(), 1);
  });

  it("ends what was wanted only once it is answered", async () => {
    const { all, answer } = held();
    let ended = false;
    const wanted = all.want("a", "1", "first").then(() => {
      ended = true;
    });
    await settled();
    assert.equal(ended, false);
    await answer(0, "one");
    await wanted;
    assert.equal(ended, true);
  });

  it("forgets what is not kept, and drops its late answer", async () => {
    const { all, asked, answer, told } = held();
    all.want("a", "1", "first");
    all.want("b", "1", "other");
    await answer(1, "kept");
    all.keep(["b"]);
    await answer(0, "late");
    assert.equal(all.of("a"), null);
    assert.deepEqual(all.of("b"), now("1", "kept"));
    assert.equal(told(), 1);
    all.want("a", "1", "anew");
    assert.deepEqual(asked, ["first", "other", "anew"]);
  });
});
