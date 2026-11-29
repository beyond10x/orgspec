// Preserve public chapter URLs and source downloads shipped with orgspec 0.1.0.
const fs = require('node:fs/promises');
const path = require('node:path');

module.exports = function legacyLinks({siteDir, baseUrl, siteConfig}) {
  const root = path.dirname(siteDir);
  return {
    name: 'orgspec-legacy-links',
    async postBuild({outDir, routesPaths}) {
      const {writeRedirectMap} = await import('@beyond10x/docs-system/redirects');
      const routes = new Set(routesPaths.map(route => route.replace(/\/$/, '')));
      const redirects = [];

      function redirect(file, doc) {
        const url = baseUrl + doc;
        if (!routes.has(url)) throw new Error(`Missing destination for ${file}: ${url}`);
        redirects.push({type: 'html', from: '/' + file, to: url});
      }

      function source(file) {
        redirects.push({type: 'alias', from: '/' + file, source: file});
      }

      async function chapters(directory) {
        const files = await fs.readdir(path.join(root, directory));
        for (const file of files.filter(name => name.endsWith('.yaml'))) {
          const stem = path.posix.join(directory, path.basename(file, '.yaml'));
          redirect(stem + '.html', 'docs/' + stem);
          source(stem + '.yaml');
        }
      }

      for (const directory of ['types', 'organizations']) await chapters(directory);
      const layers = await fs.readdir(path.join(root, 'blocks'), {withFileTypes: true});
      for (const layer of layers.filter(entry => entry.isDirectory() && /^\d+-/.test(entry.name))) {
        const directory = 'blocks/' + layer.name;
        redirect(directory + '/index.html', 'docs/' + directory);
        await chapters(directory);
      }
      for (const page of ['design/building-blocks', 'design/organization-types']) {
        redirect(page + '.html', 'docs/' + page);
      }
      redirect('kpis/index.html', 'docs/kpis-catalogue');
      source('kpis/catalogue.yaml');
      await writeRedirectMap(outDir, {schema: 'b10x-redirects/v1', origin: siteConfig.url, redirects}, {aliasSourceRoot: root});
    },
  };
};
