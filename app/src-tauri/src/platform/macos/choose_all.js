(() => {
  let at = document.activeElement;
  while (at?.tagName === 'IFRAME' && at.contentDocument) at = at.contentDocument.activeElement;
  // The window cannot see inside a plugin's frame, so WebKit chooses there.
  if (at?.tagName === 'IFRAME') return true;
  const field = document.activeElement;
  if (window.tistyAllChosen) window.tistyAllChosen();
  else if (field && /^(INPUT|TEXTAREA)$/.test(field.tagName)) field.select();
  else document.execCommand('selectAll');
  return false;
})();
