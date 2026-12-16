import { elementOf, sectioned } from "./pageNodes";

const NAMES = ".page > :is(h1, h2, h3, h4, h5, h6)";
// A key that writes or takes words, which a choice reaching a section's name would leave unwritten.
const WRITING = new Set(["Backspace", "Delete", "Enter", "Tab"]);

const edgeText = (from: Node, first: boolean): Text | null => {
  const walk = from.ownerDocument?.createTreeWalker(from, NodeFilter.SHOW_TEXT);
  let found: Text | null = null;
  while (walk?.nextNode()) {
    found = walk.currentNode as Text;
    if (first) return found;
  }
  return found;
};

/**
 * On a task a section's name is not written in place, so a choice reaching one is no place the browser writes in,
 * and a key over it would be lost. Before the key acts, the choice is kept to the section it started in.
 */
export const sectionChoiceOn = (page: Document) => (event: KeyboardEvent) => {
  if (event.isComposing || event.ctrlKey || event.metaKey || event.altKey) return;
  if (event.key.length !== 1 && !WRITING.has(event.key)) return;
  if (!sectioned(page)) return;
  const held = page.getSelection();
  if (!held || held.isCollapsed || !held.anchorNode || !held.focusNode || !held.rangeCount) return;
  const range = held.getRangeAt(0);
  const names = [...page.querySelectorAll(NAMES)].filter((one) => range.intersectsNode(one));
  if (!names.length) return;
  const start = elementOf(held.anchorNode)?.closest(".page > *");
  if (!start || start.matches(NAMES)) return;
  const back =
    held.anchorNode === held.focusNode
      ? held.focusOffset < held.anchorOffset
      : Boolean(
          held.anchorNode.compareDocumentPosition(held.focusNode) &
            Node.DOCUMENT_POSITION_PRECEDING,
        );
  let edge = start;
  for (
    let next = back ? start.previousElementSibling : start.nextElementSibling;
    next && !next.matches(NAMES);
    next = back ? next.previousElementSibling : next.nextElementSibling
  )
    if (next.matches("[data-at]") && !next.matches('[contenteditable="false"]')) edge = next;
  const text = edgeText(edge, back);
  if (text) held.extend(text, back ? 0 : text.data.length);
};
