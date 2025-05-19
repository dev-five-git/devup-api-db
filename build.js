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

async function buildNodeSql() {
  await spawn('cargo', ['clean'], {
    cwd: './sql/libs/node/sqlite',
    stdio: 'inherit',
  })
  await spawn('pnpm', ['build'], {
    cwd: './sql/libs/node/sqlite',
    stdio: 'inherit',
    shell: true,
  })
  await spawn('cargo', ['clean'], {
    cwd: './sql/libs/node/postgres',
    stdio: 'inherit',
  })
  await spawn('pnpm', ['build'], {
    cwd: './sql/libs/node/postgres',
    stdio: 'inherit',
    shell: true,
  })
  await spawn('cargo', ['clean'], {
    cwd: './sql/libs/node/mysql',
    stdio: 'inherit',
  })
  await spawn('pnpm', ['build'], {
    cwd: './sql/libs/node/mysql',
    stdio: 'inherit',
    shell: true,
  })
}
await buildNodeSql()
