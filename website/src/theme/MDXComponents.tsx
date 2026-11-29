/**
 * The MDX vocabulary of this site: the docs-system's, plus the components the generated pages of
 * the building blocks, the architectures and the KPI catalogue use without an import.
 */
import {Children, isValidElement, type ComponentProps, type ReactNode} from 'react';
import MDXComponents from '@theme-original/MDXComponents';
import ArchitectureFrame from '@site/src/components/blocks/ArchitectureFrame';
import BlockHeader from '@site/src/components/blocks/BlockHeader';
import Anchor from '@site/src/components/blocks/Anchor';
import BlockMap from '@site/src/components/blocks/BlockMap';
import KpiCatalogue from '@site/src/components/blocks/KpiCatalogue';
import Lifecycle from '@site/src/components/blocks/Lifecycle';
import '@site/src/components/blocks/blocks.css';

const ThemeCode = MDXComponents.code;

/**
 * Inline code with the break points of src/rehype/codeBreaks.ts (text and `<wbr>` only, on one
 * line) stays inline code: the theme draws any code whose children are not one string as a code
 * block (SUF-015).
 */
function Code(props: ComponentProps<'code'>): ReactNode {
  const parts = Children.toArray(props.children);
  const broken =
    parts.length > 1 &&
    parts.every((p) => (typeof p === 'string' && !p.includes('\n')) || (isValidElement(p) && p.type === 'wbr'));
  return broken ? <code {...props} /> : <ThemeCode {...props} />;
}

export default {
  ...MDXComponents,
  code: Code,
  Anchor,
  ArchitectureFrame,
  BlockHeader,
  BlockMap,
  KpiCatalogue,
  Lifecycle,
};
