import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useState } from "react";
import { cmedVerificar, cnesVerificar, consultarAtualizacao, producaoVerificar, tissXsdVerificar, tussConsensoVerificar, tussVerificar, verificarDados } from "../api/comandos";
import { useProducao, useSituacao, useUnidades } from "./consultas";
import { useTarefas } from "./tarefas";

const SEIS_HORAS = 6 * 60 * 60 * 1000;
const ESPERA_INICIAL = 5000;

/**
 * Vigia de atualizações: 5 s depois de abrir e a cada 6 h confere (sem baixar nada) se há competência nova ou
 * republicada do SIGTAP, CNES mais novo nas UFs carregadas e versão nova do programa. Cortesia com o servidor:
 * não confere no meio de um download nem na primeira execução. Falha de rede não vira alerta: fica no painel.
 */
export function useAtualizacoes() {
  const cliente = useQueryClient();
  const [pronto, setPronto] = useState(false);
  useEffect(() => {
    const t = setTimeout(() => setPronto(true), ESPERA_INICIAL);
    return () => clearTimeout(t);
  }, []);
  const situacao = useSituacao().data;
  const { tarefas } = useTarefas();
  const ocupado = Object.values(tarefas).some((t) => t.ativa);
  const livre = pronto && !ocupado && !!situacao && !situacao.primeira_execucao && !situacao.bloqueio;
  const comUf = (useUnidades().data?.ufs.length ?? 0) > 0;
  const comProducao = (useProducao().data?.ufs.length ?? 0) > 0;
  const opcoes = { staleTime: SEIS_HORAS, refetchInterval: SEIS_HORAS, retry: false } as const;

  const dados = useQuery({ queryKey: ["atualizacoes", "sigtap"], queryFn: async () => (await verificarDados()) ?? null, enabled: livre, ...opcoes });
  const cnes = useQuery({ queryKey: ["atualizacoes", "cnes"], queryFn: async () => (await cnesVerificar()) ?? null, enabled: livre && comUf, ...opcoes });
  const producao = useQuery({ queryKey: ["atualizacoes", "producao"], queryFn: async () => (await producaoVerificar()) ?? null, enabled: livre && comProducao, ...opcoes });
  const tuss = useQuery({ queryKey: ["atualizacoes", "tuss"], queryFn: async () => (await tussVerificar()) ?? null, enabled: livre, ...opcoes });
  const cmed = useQuery({ queryKey: ["atualizacoes", "cmed"], queryFn: async () => (await cmedVerificar()) ?? null, enabled: livre, ...opcoes });
  const consenso = useQuery({ queryKey: ["atualizacoes", "consenso"], queryFn: async () => (await tussConsensoVerificar()) ?? null, enabled: livre, ...opcoes });
  const tiss = useQuery({ queryKey: ["atualizacoes", "tiss"], queryFn: async () => (await tissXsdVerificar()) ?? null, enabled: livre, ...opcoes });
  const programa = useQuery({ queryKey: ["atualizacoes", "programa"], queryFn: async () => (await consultarAtualizacao()) ?? null, enabled: pronto, ...opcoes });

  const novosDados = dados.data && dados.data.novos.length > 0 && dados.data.escopo ? dados.data : null;
  const novasCnes = cnes.data?.novas ?? [];
  const novasProducao = producao.data?.novas ?? [];
  const novaTuss = tuss.data?.nova ? { nova: tuss.data.nova, atual: tuss.data.atual ?? null } : null;
  const novaCmed = cmed.data?.nova ? { nova: cmed.data.nova, atual: cmed.data.atual ?? null } : null;
  const novoConsenso = consenso.data?.nova ? { nova: consenso.data.nova, atual: consenso.data.atual ?? null } : null;
  const novoTiss = tiss.data?.nova ? { nova: tiss.data.nova, atual: tiss.data.atual ?? null } : null;
  const novoPrograma = programa.data?.nova ? programa.data : null;
  // O que já está sendo baixado não conta mais como novidade (o contador do topo cai ao começar, sem esperar a nova conferência).
  const baixando = { sigtap: tarefas.sigtap.ativa, cnes: tarefas.cnes.ativa, producao: tarefas.producao.ativa };
  const contaveis = (novosDados && !baixando.sigtap ? 1 : 0) + (baixando.cnes ? 0 : novasCnes.length) + (baixando.producao ? 0 : novasProducao.length);
  return {
    dados, cnes, producao, tuss, consenso, cmed, tiss, programa, novosDados, novaTuss, novoConsenso, novaCmed, novoTiss, novasCnes, novasProducao, novoPrograma,
    quantidade: contaveis + (novaTuss ? 1 : 0) + (novoConsenso ? 1 : 0) + (novaCmed ? 1 : 0) + (novoTiss ? 1 : 0) + (novoPrograma ? 1 : 0),
    ocupado,
    verificarAgora: () => cliente.invalidateQueries({ queryKey: ["atualizacoes"] }),
  };
}
