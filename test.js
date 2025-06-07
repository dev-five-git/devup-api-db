/* eslint-disable no-undef */
import { spawn, spawnSync } from 'node:child_process'
import { join } from 'node:path'

import kill from 'tree-kill'

async function runFastApi() {
  let server
  try {
    const pythonPath = join(process.cwd(), 'project/python/fastapi')
    server = spawn('uv', ['run', 'uvicorn', 'main:app'], {
      stdio: 'inherit',
      cwd: pythonPath,
      env: {
        ...process.env,
        PYTHONPATH: pythonPath,
      },
    })
    await new Promise((resolve) => setTimeout(resolve, 2000))
    const result = spawnSync(
      'pnpm',
      ['vitest', '__tests__/api', '--run', '--globals'],
      {
        stdio: 'inherit',
        shell: true,
      },
    )
    if (result.status !== 0) console.error('test failed')
  } finally {
    await new Promise((resolve, reject) => {
      kill(server.pid, 'SIGTERM', (err) => {
        if (err) reject(err)
        resolve()
      })
    })
  }
}
async function runExpress() {
  let server
  try {
    const expressPath = join(process.cwd(), 'project/node/express')
    server = spawn('pnpm', ['start'], {
      stdio: 'inherit',
      shell: true,
      cwd: expressPath,
      env: process.env,
    })
    await new Promise((resolve) => setTimeout(resolve, 2000))
    const result = spawnSync(
      'pnpm',
      ['vitest', '__tests__/api', '--run', '--globals'],
      {
        stdio: 'inherit',
        shell: true,
      },
    )
    if (result.status !== 0) console.error('test failed')
  } finally {
    await new Promise((resolve, reject) => {
      kill(server.pid, 'SIGTERM', (err) => {
        if (err) reject(err)
        resolve()
      })
    })
  }
}

const result = spawnSync(
  'pnpm',
  ['vitest', '__tests__/sql', '--run', '--globals'],
  {
    stdio: 'inherit',
    shell: true,
  },
)

if (result.status !== 0) console.error('test failed')

await runFastApi().catch((err) => {
  console.error(err)
  process.exit(1)
})

await runExpress().catch((err) => {
  console.error(err)
  process.exit(1)
})
