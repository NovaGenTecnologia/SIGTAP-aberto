import { useEffect, useState } from "react";
import { cnesEscopoOpcoes } from "../../api/comandos";
import type { OpcoesDeEscopo } from "../../api/tipos";
import { Botao } from "../../componentes/base/Botao";
import { Selecao } from "../../componentes/base/Selecao";
import { UFS } from "../../util/ufs";

type Abrangencia = "uf" | "regiao" | "municipio";
const ABRANGENCIAS = [
  { id: "uf", rotulo: "Estado inteiro (mais completo)" },
  { id: "regiao", rotulo: "Só a minha região de saúde (menor e mais rápido)" },
  { id: "municipio", rotulo: "Só o meu município (o menor)" },
];

// O escopo é o que o CNES do estado grava no computador. O download é do estado todo (o DATASUS
// publica por estado); o banco guarda só o escolhido.
export function PassoUf({ aoEscolher }: { aoEscolher: (uf: string, escopo: string) => void }) {
  const [uf, setUf] = useState<string | null>(null);
  const [abrangencia, setAbrangencia] = useState<Abrangencia>("uf");
  const [codigo, setCodigo] = useState<string | null>(null);
  const [opcoes, setOpcoes] = useState<OpcoesDeEscopo | null>(null);
  const [erro, setErro] = useState<string | null>(null);

  useEffect(() => {
    setCodigo(null);
    setOpcoes(null);
    setErro(null);
    if (abrangencia === "uf" || !uf) return;
    let ativo = true;
    cnesEscopoOpcoes(uf).then(
      (o) => ativo && setOpcoes(o),
      (e) => ativo && setErro(String(e)),
    );
    return () => { ativo = false; };
  }, [uf, abrangencia]);

  const itens = abrangencia === "regiao"
    ? (opcoes?.regioes ?? []).map((r) => ({ id: r.codigo, rotulo: `${r.nome} (${r.municipios} municípios)` }))
    : (opcoes?.municipios ?? []).map((m) => ({ id: m.codigo, rotulo: m.nome }));
  const escopo = !uf ? null : abrangencia === "uf" ? "uf" : codigo ? `${abrangencia}:${codigo}` : null;

  return (
    <div className="passo">
      <Selecao rotulo="Estado" itens={UFS} selectedKey={uf} placeholder="Escolha" onSelectionChange={(k) => setUf(String(k))} />
      <Selecao rotulo="O que guardar do CNES" itens={ABRANGENCIAS} selectedKey={abrangencia} onSelectionChange={(k) => setAbrangencia(String(k) as Abrangencia)} />
      {abrangencia !== "uf" && !erro && (
        <Selecao
          key={`${uf}-${abrangencia}`}
          rotulo={abrangencia === "regiao" ? "Região de saúde" : "Município"}
          itens={itens}
          selectedKey={codigo}
          onSelectionChange={(k) => setCodigo(k ? String(k) : null)}
          placeholder={opcoes ? "Escolha" : "Carregando"}
          isDisabled={!opcoes}
        />
      )}
      {erro && <p role="alert">{erro}</p>}
      <div className="passo__acoes">
        <Botao variante="primario" isDisabled={!escopo} onPress={() => uf && escopo && aoEscolher(uf, escopo)}>Continuar</Botao>
      </div>
    </div>
  );
}
