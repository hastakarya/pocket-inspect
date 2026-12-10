// Downloads scrcpy for this OS and puts it where Tauri expects it: the scrcpy binary as the
// externalBin src-tauri/binaries/scrcpy-<target-triple>, plus scrcpy-server (pushed to the phone)
// and, on Windows, the DLLs scrcpy.exe loads. Does nothing when they are already there.
import { createHash } from 'node:crypto'
import { execFileSync } from 'node:child_process'
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

const OUT = fileURLToPath(new URL('../src-tauri/binaries/', import.meta.url))
// Pinned: scrcpy and scrcpy-server must come from the same release
const VERSION = 'v5.0.1'
const RELEASE = `https://github.com/Genymobile/scrcpy/releases/download/${VERSION}`

// SHA-256 from the release's SHA256SUMS.txt
const ARCHIVES = {
  darwin: [
    {
      file: `scrcpy-macos-aarch64-${VERSION}.tar.gz`,
      sha256: '33611e51977a8289e2e124b220f727895181ef2eb9060e0987a4dc2db9cf0d6b',
      triple: 'aarch64-apple-darwin',
    },
    {
      file: `scrcpy-macos-x86_64-${VERSION}.tar.gz`,
      sha256: '31a5467a9e907f162b093267cbbab1276b15c6e709c2ea8159566a8d165beb50',
      triple: 'x86_64-apple-darwin',
    },
  ],
  win32: [
    {
      file: `scrcpy-win64-${VERSION}.zip`,
      sha256: 'b12a2c4ee8be317422451fc7dcf8ee20a71b5ea7ef9ad73ddd825a25316227a5',
      triple: 'x86_64-pc-windows-msvc',
    },
  ],
  // shortcut: x86-64 only, like fetch-adb.mjs; scrcpy publishes no ARM Linux build
  linux: [
    {
      file: `scrcpy-linux-x86_64-${VERSION}.tar.gz`,
      sha256: '9f969d30cc574816077edecda65719c1c70b0aee1df1ba5fa00779ac07b8fd6e',
      triple: 'x86_64-unknown-linux-gnu',
    },
  ],
}

// scrcpy.exe loads these from its own folder; tauri.windows.conf.json ships them
const WINDOWS_DLLS = [
  'avcodec-63.dll',
  'avformat-63.dll',
  'avutil-61.dll',
  'libusb-1.0.dll',
  'SDL3.dll',
  'swresample-7.dll',
]

const archives = ARCHIVES[process.platform]
if (!archives) {
  console.log(`No scrcpy download for ${process.platform}; Mirror screen won't work`)
  process.exit(0)
}

const isWindows = process.platform === 'win32'
const binFile = (triple) => `scrcpy-${triple}${isWindows ? '.exe' : ''}`
const extras = isWindows ? WINDOWS_DLLS : []
const outputs = [
  ...archives.map(({ triple }) => binFile(triple)),
  ...extras,
  'scrcpy-server',
  'scrcpy-LICENSE.txt',
]
if (outputs.every((file) => existsSync(join(OUT, file)))) process.exit(0)

const work = mkdtempSync(join(tmpdir(), 'scrcpy-'))
try {
  mkdirSync(OUT, { recursive: true })
  for (const { file, sha256, triple } of archives) {
    console.log(`Downloading ${RELEASE}/${file}`)
    const response = await fetch(`${RELEASE}/${file}`)
    if (!response.ok) throw new Error(`Download failed: ${response.status} ${response.statusText}`)
    const bytes = Buffer.from(await response.arrayBuffer())
    const actual = createHash('sha256').update(bytes).digest('hex')
    if (actual !== sha256) throw new Error(`${file} has SHA-256 ${actual}, expected ${sha256}`)

    const archive = join(work, file)
    const dir = join(work, triple)
    mkdirSync(dir)
    writeFileSync(archive, bytes)
    execFileSync('tar', ['-xf', archive, '-C', dir])

    const tools = join(dir, file.replace(/\.(tar\.gz|zip)$/, ''))
    copyFileSync(join(tools, isWindows ? 'scrcpy.exe' : 'scrcpy'), join(OUT, binFile(triple)))
    copyFileSync(join(tools, 'scrcpy-server'), join(OUT, 'scrcpy-server'))
    copyFileSync(join(tools, isWindows ? 'LICENSE.txt' : 'LICENSE'), join(OUT, 'scrcpy-LICENSE.txt'))
    for (const dll of extras) copyFileSync(join(tools, dll), join(OUT, dll))
  }
  console.log(`scrcpy ready in ${OUT}`)
} finally {
  rmSync(work, { recursive: true, force: true })
}
