import type {SidebarsConfig} from '@docusaurus/plugin-content-docs';
import generated from './src/generated/sidebar.json';

type Items = Extract<SidebarsConfig[string], unknown[]>;

const sidebars: SidebarsConfig = {
  docsSidebar: [
    'docs/index',
    'docs/getting-started',
    {
      type: 'category', label: 'Design references', collapsed: false,
      items: ['design/building-blocks', 'design/organization-types'],
    },
    {
      type: 'category', label: 'Building blocks', collapsed: false,
      link: {type: 'doc', id: 'docs/blocks/index'}, items: generated.blocks as Items,
    },
    {
      type: 'category', label: 'Organization types', collapsed: true,
      link: {type: 'doc', id: 'docs/types/index'}, items: generated.types as Items,
    },
    {
      type: 'category', label: 'Example designs', collapsed: true,
      link: {type: 'doc', id: 'docs/organizations/index'}, items: generated.organizations as Items,
    },
    'docs/kpis-catalogue',
  ],
};

export default sidebars;
