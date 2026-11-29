# Releasing Tisty

What the `pre-push` hook checks when what you push is a tag `vX.Y.Z`. A tag is
the last moment to notice that a release has nothing to tell the person who
installs it.

## The news

`scripts/news.sh` asks whether `app/src/news.json` says what changed in that
version: the window an update opens with is the only place the app says it. A
candidate is exempt, and so is a patch whose minor release already has its
entry, since the window tells that release's news again.

## What a person reads

`scripts/docs.sh` asks whether `docs/read-against` names that version, or the
minor release a patch belongs to. It is written by hand once the README, the
LEEME, PRIVACY, SECURITY, the guide that ships inside the app, the Markdown
reference and the help have been read against the release and brought up to
date. A candidate is exempt.

## The posts

`scripts/posts.mjs` asks whether `docs/posts.json` has a post waiting: a queue,
in order, of what to tell on X and Bluesky in English, which both translate for
their readers. Each post tells a real problem in the first person, then what was
done about it, and ends on a question to whoever reads; a capture goes with it
only when it shows what the post tells. Each stable release after `since` takes
the next one, counted from the stable tags, so nothing has to be marked as sent;
X gets it without its closing link, which would cost its API about thirteen
times more. A candidate posts nothing, and in CI an empty queue only turns that
last job red: the release itself goes out.

`node scripts/posts.mjs preview <version>` shows what each network would get.
The Posts workflow, run by hand from main, sends the pinned post with its reply,
or any post of the queue by its id, with the keys of the `posts` environment.
