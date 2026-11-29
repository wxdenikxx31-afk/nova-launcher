const ALLOWED = new Set(['P', 'B', 'STRONG', 'I', 'EM', 'U', 'S', 'H2', 'H3', 'H4', 'UL', 'OL', 'LI', 'BR', 'A', 'BLOCKQUOTE', 'CODE', 'HR']);

export function sanitize(html: string) {
  const doc = new DOMParser().parseFromString(`<div>${html}</div>`, 'text/html');
  const root = doc.body.firstElementChild!;

  const walk = (node: Element) => {
    for (const child of [...node.children]) {
      walk(child);
      if (!ALLOWED.has(child.tagName)) {
        child.replaceWith(...child.childNodes);
        continue;
      }
      const href = child.tagName === 'A' ? child.getAttribute('href') ?? '' : '';
      for (const attr of [...child.attributes]) child.removeAttribute(attr.name);
      if (/^https?:\/\//i.test(href)) child.setAttribute('href', href);
    }
  };

  walk(root);
  return root.innerHTML;
}
