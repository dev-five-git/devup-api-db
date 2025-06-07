from typing import TYPE_CHECKING

from devup_api_fastapi.router.crud import register_crud_router
from devup_api_fastapi.router.singleton import register_singleton_router
from devup_api_model import import_models
from devup_api_router import (
    get_all_crud_routers,
    get_all_singleton_routers,
    import_routes,
)

if TYPE_CHECKING:
    from fastapi import FastAPI


def init_devup_api(api: "FastAPI"):
    import_models()
    import_routes()

    for router in get_all_crud_routers():
        register_crud_router(api, router)
    for router in get_all_singleton_routers():
        register_singleton_router(api, router)
        # for router in get_all_custom_routers():
        #     register_crud_router(router)
        # for router in get_all_proxy_routers():
        #     register_crud_router(router)
        # for router in get_all_auth_routers():
        #     register_crud_router(router)    for router in get_all_singleton_routers():
        register_singleton_router(api, router)
    # for router in get_all_custom_routers():
    #     register_crud_router(router)
    # for router in get_all_proxy_routers():
    #     register_crud_router(router)
    # for router in get_all_auth_routers():
    #     register_crud_router(router)    # for router in get_all_proxy_routers():
    #     register_crud_router(router)
    # for router in get_all_auth_routers():
    #     register_crud_router(router)

    @api.get("/")
    def root() -> dict[str, str]:
        return {"title": "fastapi project", "description": "fastapi project"}
