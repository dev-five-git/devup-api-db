import 'reflect-metadata'

import { existsSync, rmSync, unlinkSync, writeFileSync } from 'node:fs'

import {
  Column,
  createModel,
  DevupModel,
  DevupModelColumnType,
  Func,
  Model,
} from '@devup-api/model'
import { createSqliteConnection } from '@devup-sql/sqlite'
describe.sequential('sqlite', async () => {
  if (existsSync('./__tests__/sql/migrate.db')) {
    unlinkSync('./__tests__/sql/migrate.db')
  }
  writeFileSync('./__tests__/sql/migrate.db', '')
  if (existsSync('./__tests__/sql/test-migrate-revisions')) {
    rmSync('./__tests__/sql/test-migrate-revisions', { recursive: true })
  }
  const pool = await createSqliteConnection({
    url: 'sqlite:./__tests__/sql/migrate.db',
    revisionPath: './__tests__/sql/test-migrate-revisions',
  })
  describe('migrate', () => {
    it('test', async () => {
      createModel({
        name: 'User',
        fields: {
          id: {
            type: 'BigInteger',
          },
        },
      })
      @Model()
      // eslint-disable-next-line @typescript-eslint/no-unused-vars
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
      {
        // get current revision
        expect(await pool.getCurrentRevision()).toBe(0)
        // create revision
        const nextRevision = await pool.createRevision('First', 'Create User')
        expect(nextRevision).toBe(1)
        const revisionSql = await pool.getRevisionSql(nextRevision, true)
        expect(revisionSql).toEqual([
          {
            sql: `CREATE TABLE user (id INTEGER NOT NULL,username VARCHAR(255) NOT NULL DEFAULT \`devup\`,tag TEXT NULL,created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,PRIMARY KEY (id))`,
            params: [],
          },
        ])
        expect(await pool.getCurrentRevision()).toBe(0)
        // migrate to next revision
        await pool.migrate(nextRevision)

        expect(await pool.getCurrentRevision()).toBe(1)
      }

      @Model()
      // eslint-disable-next-line @typescript-eslint/no-unused-vars
      class Setting extends DevupModel {
        @Column({
          name: 'id',
          primaryKey: true,
          autoIncrement: true,
        })
        id: number

        @Column({
          type: DevupModelColumnType.Text,
        })
        description: string
      }

      {
        // get current revision
        expect(await pool.getCurrentRevision()).toBe(1)
        // create revision
        const nextRevision = await pool.createRevision(
          'Second',
          'Create Setting',
        )
        expect(nextRevision).toBe(2)
        const revisionSql = await pool.getRevisionSql(nextRevision, true)
        expect(revisionSql).toEqual([
          {
            sql: `CREATE TABLE setting (id INTEGER NOT NULL,description TEXT NOT NULL,PRIMARY KEY (id))`,
            params: [],
          },
        ])
        expect(await pool.getCurrentRevision()).toBe(1)
        // migrate to next revision
        await pool.migrate(nextRevision)

        expect(await pool.getCurrentRevision()).toBe(2)
      }
    })
  })
})
