import 'reflect-metadata'

import { Column, DevupModel, Func, Model } from '@devup-api/model'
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
    it('test', async () => {
      @Model()
      class User extends DevupModel {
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
      // get current revision
      // const currentRevision = await pool.getCurrentRevision()
      // // create revision
      // const nextRevision = await pool.createRevision()
      // const revisionSql = await pool.getRevisionSql(nextRevision, true)
      // console.log(revisionSql)
      // // migrate to next revision
      // await pool.migrate(nextRevision)

      // const user = new User()
      // user.username = 'devup'
      // await user.save()

      // const user = await User.findById(1)
      // expect(user?.username).toEqual('devup')

      // const user = await User.findOne({
      //   filter: {},
      // })

      // const users = await User.findAll({
      //   filter: {
      //     username: 'devup',
      //   },
      //   limit: 10,
      //   offset: 0,
      //   order: {
      //     id: 'ASC',
      //   },
      // })

      expect(0).toEqual(0)
    })
  })
})
