import type { ReactNode } from "react";
import { Tab, TabList, TabPanel, Tabs, type TabsProps } from "react-aria-components";
import "./superficie.css";

export interface AbasProps extends Omit<TabsProps, "className" | "children"> {
  rotulo: string;
  /** `contagem`: número em etiqueta ao lado do rótulo; o nome acessível continua "Rótulo N". */
  abas: { id: string; rotulo: string; contagem?: number | string | null; conteudo: ReactNode }[];
}

export function Abas({ rotulo, abas, ...resto }: AbasProps) {
  return (
    <Tabs {...resto} className="abas">
      <TabList aria-label={rotulo} className="abas__lista">
        {abas.map((a) => <Tab key={a.id} id={a.id} className="abas__aba">{a.rotulo}{a.contagem != null && <> <span className="abas__conta">{a.contagem}</span></>}</Tab>)}
      </TabList>
      {abas.map((a) => <TabPanel key={a.id} id={a.id} className="abas__painel">{a.conteudo}</TabPanel>)}
    </Tabs>
  );
}
