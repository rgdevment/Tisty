import { useDesk } from "../desk";
import { useWent } from "../plugins/went";
import { saidPlainly } from "../refusal";
import { tipShown } from "../tipCalls";
import { useTipOffer } from "../tipOffer";
import { shown } from "../tongues";
import { upcomingKept } from "../upcoming";
import Alone from "./Alone";
import Detail from "./Detail";
import Door from "./Door";
import Pulse from "./Pulse";
import SideTurn from "./SideTurn";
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
    side,
    lane,
    upcoming,
    upcomingShown,
    corner,
    shut,
  } = useDesk();
  const spot = aside || (chosen.named === "docs" && !chosen.doc);
  const free = quiet && !offering && !waking && !alone && !starring;
  const { tip: offered, settle, silence } = useTipOffer(free && spot, chosen);
  const brainWent = useWent("brainsty");
  const tip = brainWent && offered?.go?.to === "brainsty" ? null : offered;
  const told = (problem: unknown) => setError(saidPlainly(problem));
  return (
    <>
      {beside && lane && (
        <div
          data-tauri-drag-region
          className="absolute top-0 right-0 hidden h-[50px] w-[404px] @min-[964px]:block"
        />
      )}
      {upcoming && (
        <div
          data-tauri-drag-region
          className={`absolute top-0 right-0 h-[50px] ${side === "rail" ? "w-[92px]" : "w-[324px]"} ${upcomingShown}`}
        />
      )}
      {beside ? (
        <SideTurn does="close" onTurn={shut} />
      ) : (
        aside && (
          <SideTurn
            does={upcoming ? "hide" : "show"}
            onTurn={() => upcomingKept.put({ hidden: upcoming })}
            className={upcomingShown}
          />
        )
      )}
      {beside && task && (
        <Detail
          apart={`right-3 ${dealing ? "pointer-events-none opacity-10" : ""}`}
          key={task.id}
          {...detailing(task)}
          expanded={false}
          onExpand={() => remember("sheet")}
          onCollapse={() => remember("columns")}
        />
      )}
      {upcoming && (
        <Pulse
          shape={side}
          className={upcomingShown}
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
          apart={corner}
          due={offering}
          onSettled={() => setOffering(null)}
          onOpen={() => setChosen({ named: "keeping", tab: "agents" })}
          onError={(problem) => setError(saidPlainly(problem))}
        />
      )}

      {waking && !offering && quiet && (
        <Wake
          apart={corner}
          due={waking}
          onSettled={settleWaking}
          onError={(problem) => setError(saidPlainly(problem))}
        />
      )}

      {alone && !offering && !waking && quiet && (
        <Alone
          apart={corner}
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
            apart={corner}
            onSettled={() => setStarring(false)}
            onError={(problem) => setError(saidPlainly(problem))}
          />
        )}

      {tip && free && spot && (
        <Tip
          apart={corner}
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
