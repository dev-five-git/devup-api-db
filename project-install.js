// import { spawnSync } from 'node:child_process'

// function installPython() {
//   spawnSync('poetry', ['lock'], {
//     cwd: './project/python/fastapi',
//     stdio: 'inherit',
//   })

//   spawnSync('poetry', ['remove', 'devup-api-fastapi'], {
//     cwd: './project/python/fastapi',
//     stdio: 'inherit',
//   })

//   spawnSync('poetry', ['add', '-e', '../../../libs/python/fastapi'], {
//     cwd: './project/python/fastapi',
//     stdio: 'inherit',
//   })

//   spawnSync('poetry', ['lock'], {
//     cwd: './project/python/fastapi',
//     stdio: 'inherit',
//   })

//   spawnSync('poetry', ['install', '--no-root'], {
//     cwd: './project/python/fastapi',
//     stdio: 'inherit',
//   })
// }
// installPython()
