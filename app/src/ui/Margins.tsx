import { useDesk } from "../desk";
import { saidPlainly } from "../refusal";
import { tipShown } from "../tipCalls";
import { useTipOffer } from "../tipOffer";
import { shown } from "../tongues";
import Alone from "./Alone";
import Detail from "./Detail";
import Door from "./Door";
import Pulse from "./Pulse";
import Star from "./Star";
import Tip from "./Tip";
import Wake from "./Wake";

export default function Margins() {
  const {
    aside,
    beside,
    dealing,
    task,
    detailing,
    remember,
    data,
    papers,
    chosen,
    setChosen,
    setSelected,
    offering,
    setOffering,
    starring,
    setStarring,
    quiet,
    setError,
    waking,
    settleWaking,
    alone,
    settleAlone,
  } = useDesk();
  const spot = aside || (chosen.named === "docs" && !chosen.doc);
  const free = quiet && !offering && !waking && !alone && !starring;
  const { tip, settle, silence } = useTipOffer(free && spot, chosen);
  const told = (problem: unknown) => setError(saidPlainly(problem));
  return (
    <>
      {beside && task && (
        <Detail
          apart={`${aside ? "right-3 @min-[1536px]:right-[324px]" : "right-3"} ${
            dealing ? "pointer-events-none opacity-10" : ""
          }`}
          key={task.id}
          {...detailing(task)}
          expanded={false}
          onExpand={() => remember("sheet")}
          onCollapse={() => remember("columns")}
        />
      )}
      {aside && (
        <Pulse
          apart={beside ? "hidden @min-[1536px]:flex" : "hidden @min-[884px]:flex"}
          counts={data.counts}
          lists={data.lists}
          ahead={data.ahead ?? []}
          routines={data.routines ?? []}
          papers={shown(papers.docs).filter((one) => !one.pageOf).length}
          onOpen={(id) => setSelected(id)}
          onList={(id) => {
            setSelected(undefined);
            setChosen({ named: "lists", list: id });
          }}
          onQuadrants={() => {
            setSelected(undefined);
            setChosen({ named: "quadrants" });
          }}
        />
      )}

      {offering && quiet && (offering.why === "knocked" || aside || chosen.named === "docs") && (
        <Door
          apart={
            aside
              ? "right-3 @min-[884px]:right-[324px]"
              : chosen.named === "docs"
                ? "right-3 @min-[1440px]:right-[344px]"
                : "right-3"
          }
          due={offering}
          onSettled={() => setOffering(null)}
          onOpen={() => setChosen({ named: "keeping", tab: "agents" })}
          onError={(problem) => setError(saidPlainly(problem))}
        />
      )}

      {waking && !offering && quiet && (
        <Wake
          apart={
            aside
              ? "right-3 @min-[884px]:right-[324px]"
              : chosen.named === "docs"
                ? "right-3 @min-[1440px]:right-[344px]"
                : "right-3"
          }
          due={waking}
          onSettled={settleWaking}
          onError={(problem) => setError(saidPlainly(problem))}
        />
      )}

      {alone && !offering && !waking && quiet && (
        <Alone
          apart={
            aside
              ? "right-3 @min-[884px]:right-[324px]"
              : chosen.named === "docs"
                ? "right-3 @min-[1440px]:right-[344px]"
                : "right-3"
          }
          onSettled={settleAlone}
          onError={(problem) => setError(saidPlainly(problem))}
        />
      )}

      {starring &&
        !offering &&
        !waking &&
        !alone &&
        quiet &&
        (aside || chosen.named === "docs") && (
          <Star
            apart={
              aside ? "right-3 @min-[884px]:right-[324px]" : "right-3 @min-[1440px]:right-[344px]"
            }
            onSettled={() => setStarring(false)}
            onError={(problem) => setError(saidPlainly(problem))}
          />
        )}

      {tip && free && spot && (
        <Tip
          apart={
            aside ? "right-3 @min-[884px]:right-[324px]" : "right-3 @min-[1440px]:right-[344px]"
          }
          tip={tip}
          onOk={() => {
            settle(false).catch(told);
          }}
          onNever={() => {
            settle(true).catch(told);
          }}
          onOff={() => {
            silence().catch(told);
          }}
          onGo={(to) => {
            settle(false).catch(told);
            setChosen(
              to === "brainsty" ? { named: "brainsty" } : { named: "keeping", tab: "notices" },
            );
          }}
          onShown={() => {
            tipShown().catch(told);
          }}
          onError={told}
        />
      )}
    </>
  );
}
