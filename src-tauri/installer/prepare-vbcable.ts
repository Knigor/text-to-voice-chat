import { unzipSync } from 'fflate'
import { createHash } from 'node:crypto'
import { mkdir, readFile, rm, writeFile } from 'node:fs/promises'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const archive = 'VBCABLE_Driver_Pack46.zip'
const sha256 = 'bc44e8974191a5a2427d6c979e2dab08dbb09925f3f435dfa2f0ba3e45b6eb90'
const target = fileURLToPath(new URL('../target/', import.meta.url))
const cache = join(target, archive)
const directory = join(target, 'vb-cable')

async function getPackage() {
    try {
        const bytes = await readFile(cache)
        return { bytes, cached: true }
    } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== 'ENOENT') throw error
    }

    const response = await fetch(`https://download.vb-audio.com/Download_CABLE/${archive}`, {
        signal: AbortSignal.timeout(60000)
    })
    if (!response.ok) throw new Error(`VB-CABLE download failed (HTTP ${response.status})`)
    return { bytes: new Uint8Array(await response.arrayBuffer()), cached: false }
}

const { bytes, cached } = await getPackage()
if (createHash('sha256').update(bytes).digest('hex') !== sha256) {
    throw new Error(`VB-CABLE checksum mismatch. Check the official package and remove ${cache} before retrying.`)
}

const files = unzipSync(bytes)
const names = new Set(Object.keys(files).map(name => name.toLowerCase()))
for (const name of ['VBCABLE_Setup_x64.exe', 'vbMmeCable64_win10.inf', 'vbaudio_cable64_win10.cat', 'vbaudio_cable64_win10.sys']) {
    if (!names.has(name.toLowerCase())) throw new Error(`Missing VB-CABLE file: ${name}`)
}

await mkdir(target, { recursive: true })
if (!cached) await writeFile(cache, bytes)
await rm(directory, { recursive: true, force: true })
await mkdir(directory)
for (const [name, content] of Object.entries(files)) {
    const path = resolve(directory, name)
    if (dirname(path) !== directory) throw new Error(`Unexpected VB-CABLE path: ${name}`)
    await writeFile(path, content)
}
