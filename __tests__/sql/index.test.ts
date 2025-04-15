import 'reflect-metadata'

import { Column, Func, Model } from '@devup-api/model'
import {
  createRevision,
  createSqliteConnection,
  migrate,
} from '@devup-sql/sqlite'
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
    @Model()
    class User {
      @Column({
        name: 'id',
        primaryKey: true,
        autoIncrement: true,
      })
      id?: number

      @Column({
        // server default
        default: 'devup',
      })
      username?: string

      @Column({
        // local default
        default: () => 'Hello',
      })
      tag?: string

      @Column({
        default: Func.now(),
      })
      createdAt: Date
    }
    it('test', async () => {
      const revisions = await loadRevisions()
      // create next revision from revision
      const nextRevisions = await createRevision(revisions)
      const currentRevision = await currentRevision(pool)
      // apply sql script
      const sql = getSqlFromRevision(revisions[0])
      await migrate(pool, nextRevisions)

      const user = new User()
      user.username = 'devup'
      await user.save()

      const user = await User.findById(1)
      expect(user?.username).toEqual('devup')

      expect(0).toEqual(0)
    })
  })
})
