export * from './index'

declare module './index' {
  interface DevupNodeSqlPool {
    transaction(
      callback: (tx: DevupNodeSqlTransaction) => Promise<void>,
    ): Promise<void>
  }
}
