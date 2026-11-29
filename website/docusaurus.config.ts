import type {Config} from '@docusaurus/types';
import type * as Preset from '@docusaurus/preset-classic';
import {withProductSite} from '@beyond10x/docs-system/product-site';
import path from 'node:path';
import {fileURLToPath} from 'node:url';

const siteDir = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(siteDir, '..');
const repository = 'https://github.com/beyond10x/orgspec';
const pages: Record<string, {slug: string; title: string; lede: string; sidebar_label?: string}> = {
  'docs/index.md': {
    slug: '/',
    title: 'Organization designs and checks',
    sidebar_label: 'Overview',
    lede: 'Check accountability, authority, and coordination in an organization design.',
  },
  'docs/getting-started.md': {
    slug: '/getting-started',
    title: 'Getting started',
    lede: 'Download the checker and validate an invented design on your machine.',
  },
  'design/building-blocks.md': {
    slug: '/design/building-blocks',
    title: 'Building blocks of an organization',
    sidebar_label: 'Building blocks',
    lede: 'The design behind the ESS domains, their dependencies and their contracts.',
  },
  'design/organization-types.md': {
    slug: '/design/organization-types',
    title: 'Organization types',
    lede: 'How a type narrows the blocks with vocabulary, constraints and defaults.',
  },
};

const config: Config = {
  title: 'orgspec',
  tagline: 'Organization designs you can check.',
  future: {v4: true},
  url: 'https://beyond10x.github.io',
  baseUrl: '/orgspec/',
  organizationName: 'beyond10x',
  projectName: 'orgspec',
  deploymentBranch: 'gh-pages',
  trailingSlash: false,
  onBrokenLinks: 'throw',
  onBrokenAnchors: 'throw',
  plugins: ['./legacy-links.cjs'],
  clientModules: ['./src/css/site.css'],
  markdown: {
    format: 'detect',
    hooks: {onBrokenMarkdownLinks: 'throw'},
    parseFrontMatter: async (params) => {
      const result = await params.defaultParseFrontMatter(params);
      const source = path.relative(root, params.filePath).split(path.sep).join('/');
      const page = pages[source];
      if (!page) return result;
      return {
        ...result,
        frontMatter: {...result.frontMatter, ...page, source, source_url: `${repository}/blob/main/${source}`},
      };
    },
  },
  i18n: {defaultLocale: 'en', locales: ['en']},
  presets: [
    ['classic', {
      docs: {
        path: '..',
        include: [
          'docs/*.md', 'docs/blocks/**/*.md', 'docs/types/*.md', 'docs/organizations/*.md',
          'design/building-blocks.md', 'design/organization-types.md',
        ],
        numberPrefixParser: false,
        sidebarPath: './sidebars.ts',
        routeBasePath: 'docs',
        editUrl: ({docPath}) => docPath in pages ? `${repository}/tree/main/${docPath}` : undefined,
      },
      blog: false,
    } satisfies Preset.Options],
  ],
  themeConfig: {
    navbar: {
      title: 'orgspec',
      items: [
        {to: '/docs/getting-started', label: 'Getting started', position: 'left'},
        {to: '/docs/blocks', label: 'Building blocks', position: 'left'},
        {to: '/docs/types', label: 'Organization types', position: 'left'},
        {to: '/docs/organizations', label: 'Example designs', position: 'left'},
        {to: '/docs/kpis-catalogue', label: 'KPIs', position: 'left'},
        {href: repository, label: 'GitHub', position: 'right'},
      ],
    },
    footer: {
      links: [
        {title: 'Documentation', items: [
          {label: 'Overview', to: '/docs/'},
          {label: 'Getting started', to: '/docs/getting-started'},
          {label: 'Building blocks of an organization', to: '/docs/design/building-blocks'},
          {label: 'Organization type design', to: '/docs/design/organization-types'},
        ]},
        {title: 'Reference', items: [
          {label: 'Building blocks', to: '/docs/blocks'},
          {label: 'Organization types', to: '/docs/types'},
          {label: 'Example designs', to: '/docs/organizations'},
          {label: 'KPI catalogue', to: '/docs/kpis-catalogue'},
        ]},
        {title: 'Project', items: [
          {label: 'Source', href: repository},
          {label: 'Releases', href: `${repository}/releases`},
        ]},
      ],
      copyright: 'A beyond10x project · Apache-2.0 · built with Docusaurus and the docs-system product template.',
    },
  } satisfies Preset.ThemeConfig,
};

const site = withProductSite(config, {mark: 'O'});
export default {
  ...site,
  staticDirectories: site.staticDirectories?.map((directory) =>
    directory && path.isAbsolute(directory) ? path.relative(siteDir, directory) : directory),
} satisfies Config;
