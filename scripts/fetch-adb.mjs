// Downloads Android SDK Platform-Tools for this OS and puts adb where Tauri's externalBin
// expects it: src-tauri/binaries/adb-<target-triple>. Does nothing when it is already there.
import { execFileSync } from 'node:child_process'
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

const OUT = fileURLToPath(new URL('../src-tauri/binaries/', import.meta.url))

// shortcut: Intel/AMD only on Windows and Linux; add ARM triples when building for them
const PLATFORMS = {
  darwin: { zip: 'darwin', triples: ['aarch64-apple-darwin', 'x86_64-apple-darwin'] },
  win32: { zip: 'windows', triples: ['x86_64-pc-windows-msvc'] },
  linux: { zip: 'linux', triples: ['x86_64-unknown-linux-gnu'] },
}

const platform = PLATFORMS[process.platform]
if (!platform) throw new Error(`No adb download for ${process.platform}`)

const isWindows = process.platform === 'win32'
const adbFile = (triple) => `adb-${triple}${isWindows ? '.exe' : ''}`
// adb.exe needs these two DLLs beside it; tauri.windows.conf.json ships them
const extras = isWindows ? ['AdbWinApi.dll', 'AdbWinUsbApi.dll'] : []
const outputs = [...platform.triples.map(adbFile), ...extras, 'adb-NOTICE.txt']

if (outputs.every((file) => existsSync(join(OUT, file)))) process.exit(0)

const url = `https://dl.google.com/android/repository/platform-tools-latest-${platform.zip}.zip`
console.log(`Downloading ${url}`)
const response = await fetch(url)
if (!response.ok) throw new Error(`Download failed: ${response.status} ${response.statusText}`)

const work = mkdtempSync(join(tmpdir(), 'platform-tools-'))
try {
  const zip = join(work, 'platform-tools.zip')
  writeFileSync(zip, Buffer.from(await response.arrayBuffer()))
  // bsdtar on macOS and Windows reads zip files; GNU tar on Linux does not
  if (process.platform === 'linux') execFileSync('unzip', ['-q', zip, '-d', work])
  else execFileSync('tar', ['-xf', zip, '-C', work])

  const tools = join(work, 'platform-tools')
  mkdirSync(OUT, { recursive: true })
  for (const triple of platform.triples) {
    copyFileSync(join(tools, isWindows ? 'adb.exe' : 'adb'), join(OUT, adbFile(triple)))
  }
  for (const file of extras) copyFileSync(join(tools, file), join(OUT, file))
  copyFileSync(join(tools, 'NOTICE.txt'), join(OUT, 'adb-NOTICE.txt'))
  console.log(`adb ready in ${OUT}`)
} finally {
  rmSync(work, { recursive: true, force: true })
}
