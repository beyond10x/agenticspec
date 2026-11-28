import useBrokenLinks from '@docusaurus/useBrokenLinks';

/**
 * An empty target for a link `#id` inside a table cell. MDX maps no raw `<a id>` or `<span id>` to
 * a component, so the build would not know the id; this one tells the broken-anchor check.
 */
export default function Anchor({id}: {id: string}) {
  useBrokenLinks().collectAnchor(id);
  return <span id={id} />;
}
