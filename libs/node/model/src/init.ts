import type { Express } from 'express'

export function initDevupApi(app: Express) {
  app.get('/', (_, res) => {
    res.json({
      title: 'express project',
      description: 'express project',
    })
  })
}
