import { spawn } from 'node:child_process'

async function buildPython() {
  await spawn('maturin', ['build', '--release', '--out', 'dist'], {
    cwd: './libs/python/router',
    stdio: 'inherit',
  })
  await spawn('maturin', ['build', '--release', '--out', 'dist'], {
    cwd: './libs/python/model',
    stdio: 'inherit',
  })
  await spawn('uv', ['sync', '--reinstall'], {
    cwd: './libs/python/fastapi',
    stdio: 'inherit',
  })
  await spawn('uv', ['build'], {
    cwd: './libs/python/fastapi',
    stdio: 'inherit',
  })
}
await buildPython()
