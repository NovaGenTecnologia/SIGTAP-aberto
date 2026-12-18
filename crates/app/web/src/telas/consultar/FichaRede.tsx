import { useState } from "react";
import { GrupoOpcoes } from "../../componentes/base/GrupoOpcoes";
import { TabelaDeDados, type Coluna } from "../../componentes/base/TabelaDeDados";
import { Carregando, EstadoErro, EstadoVazio } from "../../componentes/dominio/Estados";
import { useRede } from "../../dados/consultar";
import { ir } from "../../shell/rotas";
import type { EscopoDaRede, EstabelecimentoDaRede } from "../../api/tipos";
import { inteiro } from "../../util/formatos";

const ESCOPOS = [{ valor: "municipio", rotulo: "Município" }, { valor: "regiao", rotulo: "Região de saúde" }, { valor: "uf", rotulo: "Estado" }];

/** Sem unidade escolhida o programa responde com este texto; vira um convite em vez de erro. */
const semUnidade = (e: unknown) => e instanceof Error ? /nenhuma unidade escolhida/i.test(e.message) : /nenhuma unidade escolhida/i.test(String(e));

export function FichaRede({ codigo, papel = false }: { codigo: string; papel?: boolean }) {
  const [escopo, setEscopo] = useState<EscopoDaRede>("municipio");
  const q = useRede(codigo, escopo, true);

  if (q.isError) {
    if (semUnidade(q.error)) {
      if (papel) return <p className="rede__nota">Nenhuma unidade escolhida: a rede é medida a partir do município, da região de saúde e do estado da unidade escolhida em Painel.</p>;
      return <EstadoVazio titulo="Escolha a sua unidade" descricao="A rede é medida a partir do município, da região de saúde e do estado da sua unidade."
        acao={{ rotulo: "Escolher a unidade", aoAcionar: () => ir("painel") }} />;
    }
    return <EstadoErro mensagem={q.error instanceof Error ? q.error.message : String(q.error)} aoTentar={() => void q.refetch()} />;
  }
  if (q.data === undefined) return <Carregando rotulo="Procurando quem faz na rede" />;
  const r = q.data;

  const colunas: Coluna<EstabelecimentoDaRede & { id: string }>[] = [
    { id: "cnes", rotulo: "CNES", larguraMinima: 90, celula: (e) => <span className="num">{e.cnes}</span> },
    { id: "nome", rotulo: "Estabelecimento", larguraMinima: 220, celula: (e) => <span className={e.minha ? "rede__minha" : undefined}>{e.nome}{e.minha ? " (a sua unidade)" : ""}</span> },
    { id: "municipio", rotulo: "Município", larguraMinima: 140, celula: (e) => e.municipio_nome ?? e.municipio },
    { id: "tipo", rotulo: "Tipo", larguraMinima: 160, celula: (e) => e.tipo_nome ?? e.tipo },
  ];
  const linhas = r.lista.map((e) => ({ ...e, id: e.cnes }));
  const contagens = [
    { chave: "municipio", rotulo: r.municipio.nome ?? "Município", c: r.municipio },
    ...(r.regiao ? [{ chave: "regiao", rotulo: r.regiao.nome ? `Região ${r.regiao.nome}` : "Região de saúde", c: r.regiao }] : []),
    { chave: "uf", rotulo: r.uf.nome, c: r.uf },
  ];
  if (r.exige === false) {
    return (
      <section className="rede" aria-label="Quem faz na rede">
        <EstadoVazio titulo="A tabela não exige habilitação nem serviço para este procedimento"
          descricao="Pelo cadastro do CNES não dá para separar quem faz: qualquer estabelecimento pode cobrar, respeitadas as demais regras. Para ver quem produz, use a coluna de produção na busca." />
      </section>
    );
  }
  const omitidos = r.lista_total - r.lista.length;
  return (
    <section className="rede" aria-label="Quem faz na rede">
      {r.aviso_escopo && <p className="rede__aviso" role="note">{r.aviso_escopo}</p>}
      <ul className="rede__contagens" aria-label="Estabelecimentos aptos">
        {contagens.map(({ chave, rotulo, c }) => (
          <li key={chave} className="rede__contagem">
            <span>{rotulo}</span>
            <span className="rede__numero num">{inteiro(c.aptos)} <span className="rede__nota">de {inteiro(c.estabelecimentos)}</span></span>
          </li>
        ))}
      </ul>
      <GrupoOpcoes rotulo="Lista de" opcoes={r.regiao ? ESCOPOS : ESCOPOS.filter((o) => o.valor !== "regiao")} value={escopo}
        onChange={(v) => setEscopo(v as EscopoDaRede)} orientation="horizontal" />
      {linhas.length === 0
        ? <EstadoVazio titulo="Nenhum estabelecimento apto neste recorte" descricao="Aptos são os que têm as habilitações e os serviços que a tabela exige, no CNES carregado." />
        : <TabelaDeDados rotulo="Estabelecimentos aptos" colunas={colunas} linhas={linhas} altura={Math.min(Math.max(linhas.length, 1), 12) * 36 + 40} />}
      {omitidos > 0 && <p className="rede__nota">Mostrando {inteiro(r.lista.length)} de {inteiro(r.lista_total)} aptos.</p>}
      <p className="rede__nota" role="note">
        Regra de aptidão ainda não confirmada: foi montada a partir das exigências da tabela (habilitação e serviço) e não foi provada com arquivo rejeitado e retorno oficial.
        {r.competencia_cnes ? ` CNES de ${r.competencia_cnes.slice(4)}/${r.competencia_cnes.slice(0, 4)}.` : ""}
      </p>
    </section>
  );
}
