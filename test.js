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
    const result = spawnSync('pnpm', ['vitest', '--run', '--globals'], {
      stdio: 'inherit',
      shell: true,
    })
    if (result.status !== 0) console.error('test failed')
  } finally {
    if (server) {
      kill(server.pid, 'SIGTERM')
    }
  }
}

await runFastApi().catch((err) => {
  console.error(err)
  process.exit(1)
})
