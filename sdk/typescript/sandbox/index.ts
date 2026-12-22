// Cliente fino da API /api/v1/sandboxes do gateway zylos (F25.1f).
// Fora do sistema (regra "tudo em Rust", exceção para SDKs de outras linguagens): só fala
// HTTP com o gateway, sem lógica própria. Roda no Node 18+, Deno, Bun e navegador (fetch).

export interface Porta { porta: number; url: string }
export interface Sandbox {
  id: string; imagem: string; rede: boolean; portas: Porta[];
  cpus: number; memoria_mb: number; criado_em: string; expira_em: string;
}
export interface Saida {
  codigo: number | null; stdout: string; stderr: string; ms: number;
  tempo_esgotado: boolean; segundo_plano: boolean;
}
export interface PedidoSandbox {
  imagem?: string; instantaneo?: string; rede?: boolean; portas?: number[];
  cpus?: number; memoria_mb?: number; ttl_s?: number; env?: Record<string, string>;
}
export interface PedidoComando {
  comando: string; pasta?: string; env?: Record<string, string>;
  prazo_s?: number; segundo_plano?: boolean;
}

export class ErroSandbox extends Error {
  constructor(public status: number, detalhe: string) { super(`${status}: ${detalhe}`); }
}

export class Sandboxes {
  private base: string;
  constructor(gateway: string, private token?: string) {
    this.base = `${gateway.replace(/\/+$/, "")}/api/v1/sandboxes`;
  }

  private async pedir(caminho: string, init: RequestInit = {}): Promise<Response> {
    const headers = new Headers(init.headers);
    if (this.token) headers.set("authorization", `Bearer ${this.token}`);
    const r = await fetch(this.base + caminho, { ...init, headers });
    if (!r.ok) {
      const v = await r.json().catch(() => ({}));
      throw new ErroSandbox(r.status, v.detail ?? r.statusText);
    }
    return r;
  }

  private async json<T>(caminho: string, metodo: string, corpo?: unknown): Promise<T> {
    const r = await this.pedir(caminho, {
      method: metodo,
      headers: corpo === undefined ? {} : { "content-type": "application/json" },
      body: corpo === undefined ? undefined : JSON.stringify(corpo),
    });
    return r.json() as Promise<T>;
  }

  criar(p: PedidoSandbox = {}): Promise<Sandbox> { return this.json("", "POST", p); }
  async listar(): Promise<Sandbox[]> { return (await this.json<{ sandboxes: Sandbox[] }>("", "GET")).sandboxes; }
  obter(id: string): Promise<Sandbox> { return this.json(`/${id}`, "GET"); }
  exec(id: string, p: PedidoComando | string): Promise<Saida> {
    return this.json(`/${id}/exec`, "POST", typeof p === "string" ? { comando: p } : p);
  }
  async escrever(id: string, caminho: string, conteudo: string | Uint8Array): Promise<void> {
    await this.pedir(`/${id}/arquivos?caminho=${encodeURIComponent(caminho)}`, { method: "PUT", body: conteudo as BodyInit });
  }
  async ler(id: string, caminho: string): Promise<Uint8Array> {
    const r = await this.pedir(`/${id}/arquivos?caminho=${encodeURIComponent(caminho)}`);
    return new Uint8Array(await r.arrayBuffer());
  }
  async instantaneo(id: string): Promise<string> {
    return (await this.json<{ instantaneo: string }>(`/${id}/instantaneo`, "POST")).instantaneo;
  }
  renovar(id: string, ttl_s: number): Promise<Sandbox> { return this.json(`/${id}/renovar`, "POST", { ttl_s }); }
  async apagar(id: string): Promise<void> { await this.pedir(`/${id}`, { method: "DELETE" }); }
}
