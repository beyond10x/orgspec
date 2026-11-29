import type {ReactNode} from 'react';
import {useDoc} from '@docusaurus/plugin-content-docs/client';
import OriginalContent from '@theme-original/DocItem/Content';
import DecisionSimulation, {type DecisionRoute} from '@site/src/components/simulation/DecisionSimulation';
import DecisionExperiment from '@site/src/components/simulation/DecisionExperiment';
import generatedRoutes from '@site/src/generated/decision-routes.json';

const routesByDocument: Readonly<Record<string, readonly DecisionRoute[] | undefined>> = generatedRoutes;

export default function DocItemContent({children}: {children: ReactNode}): ReactNode {
  const {metadata} = useDoc();
  const routes = routesByDocument[metadata.id];
  return (
    <OriginalContent>
      {routes !== undefined && <DecisionSimulation key={metadata.id} routes={routes} />}
      {routes !== undefined && <DecisionExperiment key={metadata.id + '-experiment'} routes={routes} />}
      {children}
    </OriginalContent>
  );
}
