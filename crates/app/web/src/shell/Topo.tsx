import { useEffect, useState } from "react";
import type { CompetenciaInfo } from "../api/tipos";
import { Botao } from "../componentes/base/Botao";
import { Menu } from "../componentes/base/Menu";
import { Marca } from "../componentes/dominio/Marca";
import { Sobre } from "../telas/Sobre";
import { BotaoAtualizacoes, PainelDeAtualizacoes, PopupDeAtualizacoes } from "./Atualizacoes";
import { EscolherUnidade, EVENTO_ESCOLHER_UNIDADE } from "./EscolherUnidade";
import { PaletaDeBusca } from "./PaletaDeBusca";
import { SeletorDeCompetencia } from "./SeletorDeCompetencia";
import { TrocaDeUnidade } from "./TrocaDeUnidade";

export function Topo({ competencias, bloqueado }: { competencias: CompetenciaInfo[]; bloqueado: boolean }) {
  const [paleta, setPaleta] = useState(false);
  const [sobre, setSobre] = useState(false);
  const [atualizacoes, setAtualizacoes] = useState(false);
  const [unidade, setUnidade] = useState(false);
  useEffect(() => {
    const abrir = () => setUnidade(true);
    window.addEventListener(EVENTO_ESCOLHER_UNIDADE, abrir);
    return () => window.removeEventListener(EVENTO_ESCOLHER_UNIDADE, abrir);
  }, []);
  useEffect(() => {
    const aoTeclar = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k" && !bloqueado) { e.preventDefault(); setPaleta(true); }
    };
    window.addEventListener("keydown", aoTeclar);
    return () => window.removeEventListener("keydown", aoTeclar);
  }, [bloqueado]);
  return (
    <header className="topo">
      <div className="topo__marca"><Marca variante="horizontal" tema="negativo" altura={28} /></div>
      <TrocaDeUnidade desativado={bloqueado} />
      <div className="topo__espaco" />
      <Botao onPress={() => setPaleta(true)} isDisabled={bloqueado}>
        Buscar <kbd className="topo__atalho">Ctrl K</kbd>
      </Botao>
      <SeletorDeCompetencia competencias={competencias} desativado={bloqueado} />
      <BotaoAtualizacoes aoAbrir={() => setAtualizacoes(true)} />
      <Menu rotulo="Mais" itens={[{ id: "atualizacoes", rotulo: "Atualizações" }, { id: "sobre", rotulo: "Sobre" }]} aoEscolher={(id) => { if (id === "sobre") setSobre(true); if (id === "atualizacoes") setAtualizacoes(true); }}>Mais</Menu>
      <EscolherUnidade aberto={unidade} aoFechar={() => setUnidade(false)} />
      <PopupDeAtualizacoes aoAbrirPainel={() => setAtualizacoes(true)} />
      <PainelDeAtualizacoes aberto={atualizacoes} aoFechar={() => setAtualizacoes(false)} />
      <Sobre aberto={sobre} aoFechar={() => setSobre(false)} />
      <PaletaDeBusca aberta={paleta} aoFechar={() => setPaleta(false)} />
    </header>
  );
}
