use std::sync::atomic::AtomicUsize;

use super::*;

const ONE: &str = "one-plugin";

fn soon(ms: u64) -> Option<Instant> {
    Some(Instant::now() + Duration::from_millis(ms))
}

fn waited<T>(work: impl Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .unwrap()
        .block_on(work)
}

fn filled(calls: &Calls) -> Vec<Ticket> {
    (0..MOST_RUNNING_EACH)
        .map(|n| calls.begin(ONE, &format!("read{n}")).unwrap())
        .collect()
}

fn busy() -> Fault {
    Refused::Busy.into()
}

#[test]
fn a_write_that_finds_no_place_waits_for_one_and_a_read_is_refused_at_once() {
    let calls = Calls::default();
    let mut reads = filled(&calls);
    let done = |_: Ticket| async { Ok("written") };

    let read = waited(until_free(&calls, (ONE, "read"), None, done));
    assert_eq!(read.map_err(|fault| fault.why), Err(Refused::Busy));

    let write = waited(async {
        let work = until_free(&calls, (ONE, "write"), soon(5_000), done);
        let frees = async {
            tokio::time::sleep(Duration::from_millis(250)).await;
            reads.pop();
        };
        let (said, ()) = futures_joined(work, frees).await;
        said
    });
    assert_eq!(write.unwrap(), "written");
}

// Both to their end on this thread, with no crate only for that.
async fn futures_joined<A, B>(
    one: impl Future<Output = A>,
    two: impl Future<Output = B>,
) -> (A, B) {
    let (mut one, mut two) = (std::pin::pin!(one), std::pin::pin!(two));
    let (mut a, mut b) = (None, None);
    std::future::poll_fn(move |cx| {
        if a.is_none()
            && let std::task::Poll::Ready(said) = one.as_mut().poll(cx)
        {
            a = Some(said);
        }
        if b.is_none()
            && let std::task::Poll::Ready(said) = two.as_mut().poll(cx)
        {
            b = Some(said);
        }
        match (a.take(), b.take()) {
            (Some(a), Some(b)) => std::task::Poll::Ready((a, b)),
            (still, too) => {
                (a, b) = (still, too);
                std::task::Poll::Pending
            }
        }
    })
    .await
}

#[test]
fn the_next_place_is_of_the_write_that_waits_longest_and_no_read_takes_it() {
    let calls = Calls::default();
    let mut reads = filled(&calls);
    let first = calls.line_up(ONE, "first");
    let second = calls.line_up(ONE, "second");

    reads.pop();
    assert_eq!(calls.begin(ONE, "read").err(), Some(Refused::Busy));
    assert_eq!(calls.begin(ONE, "second").err(), Some(Refused::Busy));
    let its = calls.begin(ONE, "first").unwrap();
    drop(first);

    reads.pop();
    assert_eq!(calls.begin(ONE, "read").err(), Some(Refused::Busy));
    assert!(calls.begin(ONE, "second").is_ok());
    drop((second, its));
    assert!(calls.begin(ONE, "read").is_ok());
}

#[test]
fn a_write_in_line_of_a_plugin_that_fills_its_own_share_leaves_the_others_their_places() {
    let calls = Calls::default();
    let _reads = filled(&calls);
    let _lined: Vec<InLine> = (0..MOST_RUNNING)
        .map(|n| calls.line_up(ONE, &format!("w{n}")))
        .collect();

    assert!(calls.begin("other-plugin", "read").is_ok());
}

#[test]
fn a_write_told_busy_is_made_again_until_it_lands_and_never_after() {
    let calls = Calls::default();
    let made = AtomicUsize::new(0);

    let said = waited(until_free(&calls, (ONE, "w"), soon(5_000), |_| {
        let nth = made.fetch_add(1, Ordering::Relaxed);
        async move { if nth < 2 { Err(busy()) } else { Ok(nth) } }
    }));

    assert_eq!(said.unwrap(), 2);
    assert_eq!(made.into_inner(), 3);
    assert_eq!(calls.running(), 0);
}

#[test]
fn between_two_tries_it_holds_no_place() {
    let calls = Calls::default();

    waited(async {
        let work = until_free(&calls, (ONE, "w"), soon(700), |_| async {
            Err::<(), _>(busy())
        });
        let looks = async {
            tokio::time::sleep(Duration::from_millis(100)).await;
            calls.running()
        };
        let (said, running) = futures_joined(work, looks).await;
        assert_eq!(said.unwrap_err().why, Refused::Busy);
        assert_eq!(running, 0);
    });
}

#[test]
fn what_is_refused_for_anything_else_is_told_at_once() {
    let calls = Calls::default();
    let made = AtomicUsize::new(0);

    let said = waited(until_free(&calls, (ONE, "w"), soon(5_000), |_| {
        made.fetch_add(1, Ordering::Relaxed);
        async { Err::<(), _>(Refused::Changed.into()) }
    }));

    assert_eq!(said.unwrap_err().why, Refused::Changed);
    assert_eq!(made.into_inner(), 1);
}

#[test]
fn one_taken_back_between_two_tries_is_not_made_again() {
    let calls = Calls::default();
    let made = AtomicUsize::new(0);

    let said = waited(until_free(&calls, (ONE, "w"), soon(5_000), |ticket| {
        made.fetch_add(1, Ordering::Relaxed);
        drop(ticket);
        calls.cancel(ONE, "w");
        async { Err::<(), _>(busy()) }
    }));

    assert_eq!(said.unwrap_err().why, Refused::Cancelled);
    assert_eq!(made.into_inner(), 1);
}

#[test]
fn only_what_changes_something_of_the_person_or_of_the_plugin_waits() {
    for method in [
        Method::DocsUpdate,
        Method::DocsAppend,
        Method::DocsAddEntry,
        Method::DocsCreate,
        Method::DocsUnflag,
        Method::DocsMoveEntry,
        Method::TasksCreate,
        Method::TasksUpdate,
        Method::TasksUpdateSteps,
        Method::TasksAddNote,
        Method::StoreSet,
        Method::StoreDelete,
    ] {
        assert!(waits(method), "{method:?}");
    }
    for method in [
        Method::DocsGet,
        Method::DocsSearch,
        Method::TasksList,
        Method::StoreGet,
        Method::StoreList,
        Method::UiSetItems,
        Method::TreeShow,
    ] {
        assert!(!waits(method), "{method:?}");
    }
}
