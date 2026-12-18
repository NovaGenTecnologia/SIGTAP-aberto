import { useEffect, useState } from "react";
import type { OpcoesDeEscopo } from "../../api/tipos";
import { Botao } from "../base/Botao";
import { Selecao } from "../base/Selecao";

type Abrangencia = "uf" | "regiao" | "macro" | "municipio";
const ABRANGENCIAS = [
  { id: "uf", rotulo: "Estado inteiro" },
  { id: "regiao", rotulo: "Só uma região de saúde" },
  { id: "macro", rotulo: "Só uma macrorregião de saúde" },
  { id: "municipio", rotulo: "Só um município" },
];

/** Escolha de escopo geográfico de uma UF: estado inteiro, região de saúde ou município. */
export function SeletorDeEscopo({ uf, rotulo, buscar, desabilitado, aoAplicar, aoFechar }: {
  uf: string; rotulo: string; desabilitado?: boolean;
  buscar: (uf: string) => Promise<OpcoesDeEscopo>;
  aoAplicar: (escopo: string) => void; aoFechar: () => void;
}) {
  const [abrangencia, setAbrangencia] = useState<Abrangencia>("uf");
  const [codigo, setCodigo] = useState<string | null>(null);
  const [opcoes, setOpcoes] = useState<OpcoesDeEscopo | null>(null);
  const [erro, setErro] = useState<string | null>(null);

  useEffect(() => {
    setCodigo(null);
    setOpcoes(null);
    setErro(null);
    if (abrangencia === "uf") return;
    let ativo = true;
    buscar(uf).then((o) => ativo && setOpcoes(o), (e) => ativo && setErro(e instanceof Error ? e.message : String(e)));
    return () => { ativo = false; };
  }, [uf, abrangencia, buscar]);

  const itens = abrangencia === "regiao" || abrangencia === "macro"
    ? (abrangencia === "macro" ? (opcoes?.macrorregioes ?? []) : (opcoes?.regioes ?? [])).map((r) => ({ id: r.codigo, rotulo: `${r.nome} (${r.municipios} municípios)` }))
    : (opcoes?.municipios ?? []).map((m) => ({ id: m.codigo, rotulo: m.nome }));
  const escopo = abrangencia === "uf" ? "uf" : codigo ? `${abrangencia}:${codigo}` : null;

  return (
    <div className="dados__barra" role="group" aria-label={`Escopo de ${uf}`}>
      <div className="dados__escopo">
        <Selecao rotulo={rotulo} itens={ABRANGENCIAS} selectedKey={abrangencia} isDisabled={desabilitado} onSelectionChange={(k) => setAbrangencia(String(k) as Abrangencia)} />
      </div>
      {abrangencia !== "uf" && !erro && (
        <div className="dados__escopo">
          <Selecao key={`${uf}-${abrangencia}`} rotulo={abrangencia === "regiao" ? "Região de saúde" : abrangencia === "macro" ? "Macrorregião de saúde" : "Município"} itens={itens}
            selectedKey={codigo} onSelectionChange={(k) => setCodigo(k ? String(k) : null)}
            placeholder={opcoes ? "Escolha" : "Carregando"} isDisabled={!opcoes || desabilitado} />
        </div>
      )}
      <Botao variante="primario" isDisabled={!escopo || desabilitado} onPress={() => escopo && aoAplicar(escopo)}>Aplicar</Botao>
      <Botao onPress={aoFechar}>Fechar</Botao>
      {erro && <p role="alert" className="dados__nota">{erro}</p>}
    </div>
  );
}
