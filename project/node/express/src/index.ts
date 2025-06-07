import { initDevupApi } from '@devup-api/express'
import express from 'express'

const app = express()

initDevupApi(app)

app.listen(8000, () => {
  console.info('Server is running on port 8000')
})
