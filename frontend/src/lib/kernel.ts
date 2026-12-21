type WasmApi = {
  default: (moduleOrPath: string) => Promise<unknown>
  load_library: (text: string) => string
  check_proof: (text: string) => string
}

let api: WasmApi | null = null

export async function initializeKernel(): Promise<number> {
  const base = import.meta.env.BASE_URL;
  const [rulesResponse] = await Promise.all([
    fetch(`${base}assets/rules.txt`, { cache: 'no-store' }),
  ])
  if (!rulesResponse.ok) throw new Error('规则库资源加载失败。')
  const rulesText = await rulesResponse.text()
  const moduleUrl = new URL(`${base}pkg/p_logic.js`, window.location.href).href
  const wasmUrl = new URL(`${base}pkg/p_logic_bg.wasm`, window.location.href).href
  const loaded = await import(/* @vite-ignore */ moduleUrl) as WasmApi
  await loaded.default(wasmUrl)
  const result = loaded.load_library(rulesText)
  if (!/^\d+$/.test(result)) throw new Error(result)
  api = loaded
  return Number(result)
}

export function checkProofKernel(text: string): string {
  if (!api) throw new Error('证明内核尚未加载。')
  return api.check_proof(text)
}
