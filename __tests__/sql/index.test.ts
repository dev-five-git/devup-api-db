import { createSqliteConnection } from '@devup-sql/sqlite'
describe('sqlite', async () => {
  const pool = await createSqliteConnection({
    url: 'sqlite::memory:',
  })
  it.each([
    ['SELECT 1 as value', { value: 1 }],
    ['SELECT NULL as value', { value: null }],
    ['SELECT "A" as value', { value: 'A' }],
    ['SELECT TRUE as value', { value: 1 }],
    ['SELECT FALSE as value', { value: 0 }],
    ['SELECT 1.1 as value', { value: 1.1 }],
  ])('should select one row', async (sql, expected) => {
    expect(await pool.fetchOne(sql)).toEqual(expected)
  })
  it.each([
    ['SELECT 1 as value', [{ value: 1 }]],
    ['SELECT NULL as value', [{ value: null }]],
    ['SELECT "A" as value', [{ value: 'A' }]],
    ['SELECT TRUE as value', [{ value: 1 }]],
    ['SELECT FALSE as value', [{ value: 0 }]],
    ['SELECT 1.1 as value', [{ value: 1.1 }]],
  ])('should select all', async (sql, expected) => {
    expect(await pool.fetchAll(sql)).toEqual(expected)
  })
  it.each([
    ['SELECT NULL as value', { value: null }],
    ['SELECT "A" as value', { value: 'A' }],
    ['SELECT TRUE as value', { value: 1 }],
    ['SELECT FALSE as value', { value: 0 }],
    ['SELECT 1.1 as value', { value: 1.1 }],
  ])('should select optional', async (sql, expected) => {
    expect(await pool.fetchOptional(sql)).toEqual(expected)
  })
  describe('model', () => {
    // @Model()
    // class User {
    //   @Column(String, {
    //     primaryKey: true,
    //     autoincrement: true,
    //   })
    //   id: number
    //   @Column(String)
    //   name: string
    // }
    it('test', async () => {
      expect(0).toEqual(0)
    })
  })
})
