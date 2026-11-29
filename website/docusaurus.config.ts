import type {Config} from '@docusaurus/types';
import type * as Preset from '@docusaurus/preset-classic';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {withProductSite} from '@beyond10x/docs-system/product-site';
import rehypeCellLabels from './src/rehype/cellLabels';
import rehypeCodeBreaks from './src/rehype/codeBreaks';

// The documentation pages are the user documentation in docs/, read in place from the repository
// root. Nothing is copied into website/. The internal notes in design/ and research/ are not
// published. The table below gives each file its route, its title and the header the docs-system
// theme draws over it (lede, status, source link); the files themselves stay as they are on
// GitHub. The landing page is src/pages/index.tsx, which draws product.json with the docs-system
// product template.
//
// docs/blocks/, docs/architectures/, docs/packs/, docs/fields/ and docs/kpis-catalogue.md are written
// by agenticspec-docs (task docs:generate) from blocks/, architectures/, packs/, fields/ and
// kpis/catalogue.yaml; each carries its route, title and header in its own front matter, and draws
// with the components of src/theme/MDXComponents.tsx.

const siteDir = path.dirname(fileURLToPath(import.meta.url));
const repositoryRoot = path.resolve(siteDir, '..');
const sourceBase = 'https://github.com/beyond10x/agenticspec/blob/main/';

interface Page {
  slug: string;
  title: string;
  sidebar_label?: string;
  lede: string;
  status?: 'planned';
}

const pages: Record<string, Page> = {
  'docs/index.md': {
    slug: '/',
    title: 'What agenticspec is',
    sidebar_label: 'Overview',
    lede: 'Architect, simulate, optimize, evaluate and deploy agentic architectures, from one specification of building blocks.',
  },
  'docs/getting-started.md': {
    slug: '/getting-started',
    title: 'Getting started',
    lede: 'Install agenticspec, fill the store and open the dashboard.',
  },
  'docs/dashboard.md': {
    slug: '/dashboard',
    title: 'Dashboard',
    lede: 'The live web UI, its data endpoints and the dashboard file.',
  },
  'docs/kpis.md': {
    slug: '/kpis',
    title: 'KPIs',
    lede: 'Each figure of the KPI report and how to read it.',
  },
  'docs/queries.md': {
    slug: '/queries',
    title: 'Queries',
    lede: 'Find the places in your sessions where something happened, with the sq query language.',
  },
  'docs/patterns.md': {
    slug: '/patterns',
    title: 'Patterns and procedures',
    lede: 'Find repeated runs of tool calls and export them as draft procedures.',
  },
  'docs/privacy.md': {
    slug: '/privacy',
    title: 'Privacy',
    lede: 'What the store holds, what it does not, and how secrets are handled.',
  },
  'docs/library.md': {
    slug: '/library',
    title: 'Records library',
    lede: 'Write session records from your own program, such as an LLM gateway.',
  },
  'docs/scenarios.md': {
    slug: '/scenarios',
    title: 'Scenarios and task corpora',
    lede: 'Test an architecture with given inputs and scripted outside parts, and check the events it should record.',
  },
  'docs/contract.md': {
    slug: '/contract',
    title: 'The contract of an architecture',
    sidebar_label: 'Contract',
    lede: 'The ports a runtime implements, derived from the building blocks, and the contract of each architecture.',
  },
  'docs/studio.md': {
    slug: '/studio',
    title: 'agenticstudio',
    lede: 'Open an architecture as a draft, change it with patches, and see its graph and its check.',
  },
  'docs/deployment.md': {
    slug: '/deployment',
    title: 'Deploying an architecture',
    sidebar_label: 'Deploying an architecture',
    lede: 'The binding and its packing, admission, and the deployment bundle a target translates.',
  },
};

const config: Config = {
  title: 'agenticspec',
  tagline: 'Architect, simulate, optimize, evaluate and deploy agentic architectures.',

  future: {v4: true},
  url: 'https://beyond10x.github.io',
  baseUrl: '/agenticspec/',
  organizationName: 'beyond10x',
  projectName: 'agenticspec',
  deploymentBranch: 'gh-pages',
  trailingSlash: false,
  onBrokenLinks: 'throw',
  onBrokenAnchors: 'throw',

  markdown: {
    format: 'detect',
    hooks: {onBrokenMarkdownLinks: 'throw'},
    parseFrontMatter: async (params) => {
      const result = await params.defaultParseFrontMatter(params);
      const file = path.relative(repositoryRoot, params.filePath).split(path.sep).join('/');
      const page = pages[file];
      if (!page) return result;
      return {
        ...result,
        frontMatter: {
          ...result.frontMatter,
          ...page,
          source: file,
          source_url: sourceBase + file,
        },
      };
    },
  },
  i18n: {defaultLocale: 'en', locales: ['en']},
  // The flag of version B of the S-06 decision (SUF-026): `?tables=rows` (or `?tables=` to drop it)
  // keeps the choice in the browser, and with it on a table row is drawn as one block below 997 px
  // (blocks.css). Set before the first paint, so the page loads in its final layout. Off by default.
  headTags: [
    {
      tagName: 'script',
      attributes: {},
      innerHTML:
        "try{var q=new URLSearchParams(location.search).get('tables');if(q!==null)localStorage.setItem('as-tables',q);if(localStorage.getItem('as-tables')==='rows')document.documentElement.setAttribute('data-as-tables','rows')}catch(e){}",
    },
  ],

  presets: [
    [
      'classic',
      {
        docs: {
          path: '..',
          include: ['docs/*.md', 'docs/ladder.mdx', 'docs/blocks/**/*.md', 'docs/architectures/*.md', 'docs/catalog/*.md', 'docs/packs/**/*.md', 'docs/fields/**/*.md'],
          numberPrefixParser: false,
          // A name in a table cell breaks between its words, never inside one (SUF-015); each body
          // cell carries the name of its column for version B of the S-06 decision (SUF-026).
          rehypePlugins: [rehypeCodeBreaks, rehypeCellLabels],
          sidebarPath: './sidebars.ts',
          routeBasePath: 'docs',
          // A generated page is changed through its sources, so it has no edit link.
          editUrl: ({docPath}) =>
            /^docs\/(blocks\/|architectures\/|catalog\/|packs\/|fields\/|kpis-catalogue\.md$)/.test(docPath)
              ? undefined
              : `https://github.com/beyond10x/agenticspec/tree/main/${docPath}`,
        },
        blog: false,
      } satisfies Preset.Options,
    ],
  ],

  themeConfig: {
    navbar: {
      title: 'agenticspec',
      items: [
        {to: '/docs/getting-started', label: 'Getting started', position: 'left'},
        {to: '/docs/kpis', label: 'KPIs', position: 'left'},
        {to: '/docs/queries', label: 'Queries', position: 'left'},
        {to: '/docs/blocks', label: 'Building blocks', position: 'left'},
        {to: '/docs/catalog', label: 'Catalog', position: 'left'},
        {to: '/docs/privacy', label: 'Privacy', position: 'left'},
        {href: 'https://github.com/beyond10x/agenticspec', label: 'GitHub', position: 'right'},
      ],
    },
    footer: {
      links: [
        {
          title: 'Documentation',
          items: [
            {label: 'Overview', to: '/docs/'},
            {label: 'Getting started', to: '/docs/getting-started'},
            {label: 'Dashboard', to: '/docs/dashboard'},
            {label: 'KPIs', to: '/docs/kpis'},
            {label: 'Queries', to: '/docs/queries'},
            {label: 'Patterns and procedures', to: '/docs/patterns'},
            {label: 'Privacy', to: '/docs/privacy'},
            {label: 'Records library', to: '/docs/library'},
          ],
        },
        {
          title: 'Building blocks',
          items: [
            {label: 'Layer map', to: '/docs/blocks'},
            {label: 'Architectures', to: '/docs/architectures'},
            {label: 'KPI catalogue', to: '/docs/kpis-catalogue'},
          ],
        },
        {
          title: 'Project',
          items: [
            {label: 'Source', href: 'https://github.com/beyond10x/agenticspec'},
            {label: 'README', href: 'https://github.com/beyond10x/agenticspec/blob/main/README.md'},
          ],
        },
      ],
      copyright: 'A beyond10x project · Apache-2.0 · built with Docusaurus and the docs-system product template.',
    },
  } satisfies Preset.ThemeConfig,
};

const site = withProductSite(config, {mark: 'S'});

// withProductSite adds its static directories as absolute paths, which the build would ship in its
// bundle; they are made relative to the site so no machine path reaches the built site.
export default {
  ...site,
  staticDirectories: site.staticDirectories?.map((directory) =>
    directory && path.isAbsolute(directory) ? path.relative(siteDir, directory) : directory,
  ),
} satisfies Config;
