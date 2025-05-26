import 'reflect-metadata'

import { existsSync, rmSync, unlinkSync, writeFileSync } from 'node:fs'

import {
  Column,
  DevupModel,
  DevupModelColumnType,
  Func,
  Model,
} from '@devup-api/model'
import { createSqliteConnection } from '@devup-sql/sqlite'
describe.sequential('sqlite', async () => {
  if (existsSync('./__tests__/sql/test.db')) {
    unlinkSync('./__tests__/sql/test.db')
  }
  writeFileSync('./__tests__/sql/test.db', '')

  if (existsSync('./__tests__/sql/test-index-revisions')) {
    rmSync('./__tests__/sql/test-index-revisions', { recursive: true })
  }
  const pool = await createSqliteConnection({
    url: 'sqlite:./__tests__/sql/test.db',
    revisionPath: './__tests__/sql/test-index-revisions',
    maxConnections: 5,
    minConnections: 2,
  })
  it.each([
    ['SELECT 1 as value', { value: 1 }],
    ['SELECT NULL as value', { value: null }],
    ['SELECT "A" as value', { value: 'A' }],
    ['SELECT TRUE as value', { value: 1 }],
    ['SELECT FALSE as value', { value: 0 }],
    ['SELECT 1.1 as value', { value: 1.1 }],
  ])('should select one row', async (sql, expected) => {
    await expect(pool.fetchOne(sql)).resolves.toEqual(expected)
  })
  it.each([
    ['SELECT 1 as value', [{ value: 1 }]],
    ['SELECT NULL as value', [{ value: null }]],
    ['SELECT "A" as value', [{ value: 'A' }]],
    ['SELECT TRUE as value', [{ value: 1 }]],
    ['SELECT FALSE as value', [{ value: 0 }]],
    ['SELECT 1.1 as value', [{ value: 1.1 }]],
  ])('should select all', async (sql, expected) => {
    await expect(pool.fetchAll(sql)).resolves.toEqual(expected)
  })
  it.each([
    ['SELECT NULL as value', { value: null }],
    ['SELECT "A" as value', { value: 'A' }],
    ['SELECT TRUE as value', { value: 1 }],
    ['SELECT FALSE as value', { value: 0 }],
    ['SELECT 1.1 as value', { value: 1.1 }],
  ])('should select optional', async (sql, expected) => {
    await expect(pool.fetchOptional(sql)).resolves.toEqual(expected)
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
        id: number

        @Column({
          // server default
          default: 'devup',
        })
        username: string

        @Column({
          // local default
          default: () => 'Hello',
          nullable: true,
          type: DevupModelColumnType.Text,
        })
        tag?: string

        @Column({
          default: Func.now(),
          type: DevupModelColumnType.DateTime,
        })
        createdAt: Date
      }

      const hasRevision = await pool.hasRevision()
      expect(hasRevision).toBe(false)
      if (!hasRevision) {
        await pool.setupRevision()
      }
      // get current revision
      expect(await pool.getCurrentRevision()).toBe(0)
      // create revision
      const nextRevision = await pool.createRevision('First', 'First revision')
      expect(nextRevision).toBe(1)
      const revisionSql = await pool.getRevisionSql(nextRevision, true)
      expect(revisionSql).toEqual([
        {
          sql: `CREATE TABLE user (id INTEGER NOT NULL, username VARCHAR(255) NOT NULL DEFAULT \`devup\`, tag TEXT NULL, created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP, PRIMARY KEY (id))`,
          params: [],
        },
      ])
      expect(await pool.getCurrentRevision()).toBe(0)
      // migrate to next revision
      await pool.migrate(nextRevision)

      expect(await pool.getCurrentRevision()).toBe(1)
      const date = new Date()
      const user = User.create({
        username: 'devup',
        createdAt: date,
        id: 1,
        tag: '',
      })
      expect(user).toEqual({
        username: 'devup',
        createdAt: date.toISOString(),
        id: 1,
        tag: '',
        __devup_name: 'User',
      })
      await pool.save(user)

      expect(user).toEqual({
        username: 'devup',
        createdAt: date.toISOString(),
        id: 1,
        tag: '',
        __devup_instance_id: {
          id: 1,
        },
        __devup_name: 'User',
      })
      expect(await pool.fetchAll('SELECT COUNT(*) as count FROM user')).toEqual(
        [
          {
            count: 1,
          },
        ],
      )
      const ac = await pool.begin()
      // assign __devup_instance_id to user
      const user2 = User.create({
        username: 'devup',
        createdAt: new Date(),
        id: 3,
        tag: '',
      })
      await pool.save(user2, ac)

      expect(await pool.fetchAll('SELECT COUNT(*) as count FROM user')).toEqual(
        [
          {
            count: 1,
          },
        ],
      )
      await pool.commit(ac)

      expect(await pool.fetchAll('SELECT COUNT(*) as count FROM user')).toEqual(
        [
          {
            count: 2,
          },
        ],
      )

      const user3 = User.create({
        username: 'devup',
        tag: '',
      })
      await pool.save(user3)

      expect(await pool.fetchAll('SELECT COUNT(*) as count FROM user')).toEqual(
        [
          {
            count: 3,
          },
        ],
      )

      user3.username = 'User3'
      await pool.save(user3)

      expect(
        await pool.fetchAll(
          'SELECT COUNT(*) as count FROM user WHERE username = "User3"',
        ),
      ).toEqual([
        {
          count: 1,
        },
      ])

      await pool.delete(user3)

      expect(await pool.fetchAll('SELECT COUNT(*) as count FROM user')).toEqual(
        [
          {
            count: 2,
          },
        ],
      )

      await expect(
        pool.transaction(async (ac) => {
          await pool.delete(user2, ac)
          throw new Error('test')
        }),
      ).rejects.toThrow('test')

      expect(await pool.fetchAll('SELECT COUNT(*) as count FROM user')).toEqual(
        [
          {
            count: 2,
          },
        ],
      )

      const allUsers = await pool.find(User)
      expect(allUsers).toEqual([user, user2])

      await pool.transaction(async (ac) => {
        await pool.delete(user2, ac)
        await pool.delete(user, ac)
      })
      expect(await pool.fetchAll('SELECT COUNT(*) as count FROM user')).toEqual(
        [
          {
            count: 0,
          },
        ],
      )
    })
  })
})
