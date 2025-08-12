export * from './index'
export class DevupModel {
  static create<T extends typeof DevupModel>(
    this: T,
    // eslint-disable-next-line @typescript-eslint/no-unused-vars
    params: {
      [key in ExtractFieldKeys<InstanceType<T>>]?: InstanceType<T>[key]
    },
  ): InstanceType<T> {
    throw new Error('Method not implemented.')
  }

  save(): Promise<void> {
    throw new Error('Method not implemented.')
  }

  static findById<T extends typeof DevupModel>(
    this: T,
    // eslint-disable-next-line @typescript-eslint/no-unused-vars
    id: number,
  ): Promise<InstanceType<T>> {
    throw new Error('Method not implemented.')
  }

  static findAll<T extends typeof DevupModel>(
    this: T,
    // eslint-disable-next-line @typescript-eslint/no-unused-vars
    options: DeepPartial<FindOptions<InstanceType<T>>>,
  ): Promise<InstanceType<T>[]> {
    throw new Error('Method not implemented.')
  }

  static findOne<T extends typeof DevupModel>(
    this: T,
    // eslint-disable-next-line @typescript-eslint/no-unused-vars
    options: DeepPartial<FilterOptions<InstanceType<T>>>,
  ): Promise<InstanceType<T>> {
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
