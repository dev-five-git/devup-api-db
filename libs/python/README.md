
```python
class User(Model):
    id: int = Column(primary_key=True)
    name: str = Column(String(100))
    email: str = Column(String(20), unique=True)

class Board(Model):
    id: int = Column(primary_key=True)
    name: String(25)
    user_id: int = Column(foreign_key="user.id")
    user: User
```