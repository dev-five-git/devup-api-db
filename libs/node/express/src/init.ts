import { importModels } from '@devup-api/model'
import { importRoutes } from '@devup-api/router'
import type { Express } from 'express'

function initDevupApi(app: Express) {
  globalThis.require = require
  importModels()
  importRoutes()
  app.get('/', (_, res) => {
    res.json({
      title: 'express project',
      description: 'express project',
    })
  })
}

export { initDevupApi }
