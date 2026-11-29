import {useEffect, useRef} from 'react';
import {useLocation} from '@docusaurus/router';
import useBrokenLinks from '@docusaurus/useBrokenLinks';

/**
 * An empty target for a link `#id` inside a table cell. MDX maps no raw `<a id>` or `<span id>` to
 * a component, so the build would not know the id; this one tells the broken-anchor check.
 *
 * While the address names the id, the table row that holds it carries `as-target`, so a reader who
 * followed a type link sees which row it led to (SUF-018). The address is read from the router, so
 * the mark also follows a link from the page of another block, which `:target` does not see.
 */
export default function Anchor({id}: {id: string}) {
  useBrokenLinks().collectAnchor(id);
  const ref = useRef<HTMLSpanElement>(null);
  const {hash} = useLocation();
  useEffect(() => {
    const row = ref.current?.closest('tr');
    if (!row) return undefined;
    row.classList.toggle('as-target', decodeURIComponent(hash) === `#${id}`);
    return () => row.classList.remove('as-target');
  }, [hash, id]);
  return <span id={id} ref={ref} />;
}
