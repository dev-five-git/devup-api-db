export * from './index'
import { DevupModel } from '@devup-api/model'

declare module './index' {
  interface DevupNodeSqlPool {
    transaction(
      callback: (tx: DevupNodeSqlTransaction) => Promise<void>,
    ): Promise<void>
    find<M extends typeof DevupModel>(
      model: M,
      tx?: DevupNodeSqlTransaction,
    ): Promise<M[]>
  }
}
