import type {ReactNode} from 'react';
import {useDoc} from '@docusaurus/plugin-content-docs/client';
import OriginalContent from '@theme-original/DocItem/Content';
import DecisionSimulation, {type DecisionRoute} from '@site/src/components/simulation/DecisionSimulation';
import generatedRoutes from '@site/src/generated/decision-routes.json';

const routesByDocument: Readonly<Record<string, readonly DecisionRoute[] | undefined>> = generatedRoutes;

export default function DocItemContent({children}: {children: ReactNode}): ReactNode {
  const {metadata} = useDoc();
  const routes = routesByDocument[metadata.id];
  return (
    <OriginalContent>
      {routes !== undefined && <DecisionSimulation key={metadata.id} routes={routes} />}
      {children}
    </OriginalContent>
  );
}
