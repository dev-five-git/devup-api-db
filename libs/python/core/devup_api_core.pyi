
# router
from typing import Iterable


class CrudRouter:
    def __init__(self) -> None:
        pass

class SingletonRouter:
    def __init__(self) -> None:
        pass
class ProxyRouter:
    def __init__(self) -> None:
        pass
class CustomRouter:
    def __init__(self) -> None:
        pass
class AuthRouter:
    def __init__(self) -> None:
        pass
# model
class Model:
    def __init__(self, *args, **kwargs):
        ...
class Column:
    def __init__(self, *args, **kwargs):
        pass

# schema
class Schema:
    def __init__(self, *args, **kwargs):
        pass
class Field:
    def __init__(self, *args, **kwargs):
        pass

# utils

def import_routes():
    ...

def import_models():
    ...

def get_all_crud_routers() -> Iterable[CrudRouter]:
    ...
def get_all_singleton_routers() -> Iterable[SingletonRouter]:
    ...
def get_all_proxy_routers() -> Iterable[ProxyRouter]:
    ...
def get_all_custom_routers() -> Iterable[CustomRouter]:
    ...
def get_all_auth_routers() -> Iterable[AuthRouter]:
    ...

def get_all_models() -> Iterable[Model]:
    ...
def get_all_schemas() -> Iterable[Model]:
    ...