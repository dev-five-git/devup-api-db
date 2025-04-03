from devup_api_core import import_routes, import_models, get_all_crud_routers, get_all_singleton_routers
from devup_api_fastapi.router.crud import register_crud_router
from devup_api_fastapi.router.singleton import register_singleton_router
from typing import TYPE_CHECKING
if TYPE_CHECKING:
    from fastapi import FastAPI

def init(api: "FastAPI"):
    import_models()
    import_routes()

    for router in get_all_crud_routers():
        register_crud_router(api,router)
    for router in get_all_singleton_routers():
        register_singleton_router(api,router)
    # for router in get_all_custom_routers():
    #     register_crud_router(router)
    # for router in get_all_proxy_routers():
    #     register_crud_router(router)
    # for router in get_all_auth_routers():
    #     register_crud_router(router)