// Writes src/assets/licenses.json, the list behind Settings → About → Open-source licenses.
// Run `pnpm notices` after adding or updating a dependency.
import { execFileSync } from 'node:child_process'
import { writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const root = fileURLToPath(new URL('..', import.meta.url))
const readJson = (command, args, cwd) =>
  JSON.parse(execFileSync(command, args, { cwd, encoding: 'utf8', maxBuffer: 64 << 20 }))

const npm = Object.values(readJson('pnpm', ['licenses', 'list', '--prod', '--json'], root))
  .flat()
  .flatMap(({ name, versions, license }) => versions.map((version) => ({ name, version, license })))

// Every crate in Cargo.lock, all platforms; path crates (this app) have no source
const metadata = ['metadata', '--format-version', '1', '--locked']
const cargo = readJson('cargo', metadata, `${root}src-tauri`)
  .packages.filter((pkg) => pkg.source)
  .map(({ name, version, license }) => ({ name, version, license: license ?? 'Custom' }))

// Bundled by scripts/fetch-adb.mjs and scripts/fetch-scrcpy.mjs
const adb = { name: 'Android SDK Platform-Tools (adb)', version: '', license: 'Apache-2.0' }
const scrcpy = { name: 'scrcpy', version: '5.0.1', license: 'Apache-2.0' }

const all = [...npm, ...cargo, adb, scrcpy].sort((a, b) => a.name.localeCompare(b.name))
const json = `[\n${all.map((item) => JSON.stringify(item)).join(',\n')}\n]\n`
writeFileSync(`${root}src/assets/licenses.json`, json)
console.log(`${all.length} packages written to src/assets/licenses.json`)
