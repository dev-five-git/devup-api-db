
```typescript
class User extends Model:
    id: number = Field(Integer, {
        primaryKey: true
    })

class Board extends Model {
    id: number = Field(Integer, {
        primaryKey: true
    })
    name: string = Field(String(25))
    userId: number = Field(Integer, {
        foreignKey: "user.id"
    })
    user: User
}
```