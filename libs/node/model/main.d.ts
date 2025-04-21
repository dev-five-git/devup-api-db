export * from './index'
export class DevupModel {
  save(): Promise<void> {
    throw new Error('Method not implemented.')
  }

  static findById<T, I extends InstanceType<T>>(
    this: T,
    // eslint-disable-next-line @typescript-eslint/no-unused-vars
    id: number,
  ): Promise<I> {
    throw new Error('Method not implemented.')
  }

  static findAll<T, I extends InstanceType<T>>(
    this: T,
    // eslint-disable-next-line @typescript-eslint/no-unused-vars
    options: DeepPartial<FindOptions<I>>,
  ): Promise<I[]> {
    throw new Error('Method not implemented.')
  }

  static findOne<T, I extends InstanceType<T>>(
    this: T,
    // eslint-disable-next-line @typescript-eslint/no-unused-vars
    options: DeepPartial<FilterOptions<I>>,
  ): Promise<I> {
    throw new Error('Method not implemented.')
  }
}

type FilterOptions<T> = {
  filter: { [key in ExtractFieldKeys<T>]: T[key] }
}

type FindOptions<T> = FilterOptions<T> & {
  limit: number
  offset: number
  order: { [key in ExtractFieldKeys<T>]: 'ASC' | 'DESC' }
}

type InstanceType<T> = T extends new (...args: any[]) => infer R ? R : never
type DeepPartial<T> = {
  [P in keyof T]?: T[P] extends object ? DeepPartial<T[P]> : T[P]
}

// if T[P] is function, exclude it
type ExtractFieldKeys<T> = keyof {
  [P in keyof T as T[P] extends (...args: any[]) => any ? never : P]: never
}
