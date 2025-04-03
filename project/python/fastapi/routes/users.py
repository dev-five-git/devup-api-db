
from devup_api_fastapi import CrudRouter

from models.user import User

print(User)
CrudRouter(User)
print(User)
print("user routes")