import { spawnSync } from 'node:child_process'

function buildPython() {
  spawnSync('maturin', ['build', '--release', '--out', 'dist'], {
    cwd: './libs/python/router',
    stdio: 'inherit',
  })
  spawnSync('maturin', ['build', '--release', '--out', 'dist'], {
    cwd: './libs/python/model',
    stdio: 'inherit',
  })
  spawnSync('uv', ['sync', '--reinstall'], {
    cwd: './libs/python/fastapi',
    stdio: 'inherit',
  })
  spawnSync('uv', ['build'], {
    cwd: './libs/python/fastapi',
    stdio: 'inherit',
  })
}
buildPython()
