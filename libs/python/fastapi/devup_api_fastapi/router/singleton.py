
from typing import TYPE_CHECKING

from fastapi import Request

if TYPE_CHECKING:
    from devup_api_router import SingletonRouter
    from fastapi import FastAPI


def register_singleton_router(api: "FastAPI",singleton_router: "SingletonRouter"):

    @api.get(singleton_router.path, tags=[singleton_router.name])
    async def get_singleton(request: Request):
        return singleton_router.get_singleton(request)

    @api.put(singleton_router.path, tags=[singleton_router.name])
    async def update_singleton(request: Request):
        return singleton_router.update_singleton(request)

    @api.patch(singleton_router.path, tags=[singleton_router.name])
    async def patch_singleton(request: Request):
        return singleton_router.patch_singleton(request)

    @api.delete(singleton_router.path, tags=[singleton_router.name])
    async def delete_singleton(request: Request):
        return singleton_router.delete_singleton(request)

