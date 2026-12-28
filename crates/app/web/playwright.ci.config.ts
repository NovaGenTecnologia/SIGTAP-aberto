import { defineConfig, devices } from "@playwright/test";
import path from "node:path";

// Varredura de telas no CI (Linux) com dados 100% sintéticos: scripts/ci/gerar_sigtap_sintetico.py + ponte_ui.py.
// Variáveis: SA_CI_CLI (sigtap-aberto-cli), SA_CI_BANCO (banco sintético), SA_CI_DADOS (pasta de dados vazia).
const cli = process.env.SA_CI_CLI;
const banco = process.env.SA_CI_BANCO;
const dados = process.env.SA_CI_DADOS;
if (!cli || !banco || !dados) throw new Error("Defina SA_CI_CLI, SA_CI_BANCO e SA_CI_DADOS (veja scripts/ci/varredura_de_telas.sh).");
const raizRepo = path.resolve(import.meta.dirname, "..", "..", "..");

export default defineConfig({
  testDir: "e2e-ci",
  timeout: 30_000,
  workers: 2,
  reporter: [["list"]],
  outputDir: "test-results-ci",
  use: { baseURL: "http://127.0.0.1:8765", reducedMotion: "reduce" },
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
  webServer: {
    command: `python3 "${path.join(raizRepo, "scripts", "dev", "ponte_ui.py")}" --raiz "${path.join(import.meta.dirname, "dist")}" --cli "${cli}" --banco "${banco}" --dados "${dados}"`,
    url: "http://127.0.0.1:8765/",
    reuseExistingServer: false,
    timeout: 30_000,
  },
});
