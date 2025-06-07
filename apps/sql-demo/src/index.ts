import { createPostgresConnection } from '@devup-sql/postgres'

async function main(): Promise<void> {
  try {
    console.log('[JS] create pool')
    const pool = await createPostgresConnection({
      url: 'postgresql://postgres:postgres@localhost:5432/postgres',
    })

    console.log('[JS] execute', pool)

    const result1 = await pool.fetchAll('SELECT 3', [])
    console.info('[JS] result1', result1)
    const result2 = await pool.fetchAll('SELECT 2', [])
    console.info('[JS] result2', result2)
    const result = await pool.execute('SELECT 1', [])

    console.info('[JS] result', result)
    console.info('[JS] finish')
  } catch (error) {
    console.error('[JS] error', error)
  }
}

console.log('[JS] start')
await main()
console.log('[JS] end!')
