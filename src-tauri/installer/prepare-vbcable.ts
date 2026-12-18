import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { mkdir, readFile, readdir, rm, writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { env, platform } from 'node:process'
import { fileURLToPath } from 'node:url'

const archive = 'VBCABLE_Driver_Pack46.zip'
const sha256 = 'bc44e8974191a5a2427d6c979e2dab08dbb09925f3f435dfa2f0ba3e45b6eb90'
const target = fileURLToPath(new URL('../target/', import.meta.url))
const cache = join(target, archive)
const directory = join(target, 'vb-cable')

async function getPackage() {
    try {
        return await readFile(cache)
    } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== 'ENOENT') throw error
    }

    const response = await fetch(`https://download.vb-audio.com/Download_CABLE/${archive}`, {
        signal: AbortSignal.timeout(60000)
    })
    if (!response.ok) throw new Error(`VB-CABLE download failed (HTTP ${response.status})`)
    return new Uint8Array(await response.arrayBuffer())
}

const bytes = await getPackage()
if (createHash('sha256').update(bytes).digest('hex') !== sha256) {
    throw new Error(`VB-CABLE checksum mismatch. Check the official package and remove ${cache} before retrying.`)
}

await mkdir(target, { recursive: true })
await writeFile(cache, bytes)
await rm(directory, { recursive: true, force: true })
await mkdir(directory)
const tar = platform === 'win32' ? join(env.SystemRoot!, 'System32', 'tar.exe') : 'tar'
execFileSync(tar, ['-xf', '-', '-C', directory], { input: bytes })

const files = await readdir(directory)
for (const file of ['VBCABLE_Setup_x64.exe', 'vbMmeCable64_win10.inf', 'vbaudio_cable64_win10.cat', 'vbaudio_cable64_win10.sys', 'readme.txt']) {
    if (!files.includes(file)) throw new Error(`Missing VB-CABLE file: ${file}`)
}
