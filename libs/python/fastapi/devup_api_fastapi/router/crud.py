
from typing import TYPE_CHECKING

from fastapi import Request

if TYPE_CHECKING:
    from devup_api_router import CrudRouter
    from fastapi import FastAPI


def register_crud_router(api: "FastAPI",crud_router: "CrudRouter"):

    @api.get(crud_router.path, tags=[crud_router.name])
    async def get_list(request: Request):
        return crud_router.get_list(request)

    @api.get(f"{crud_router.path}/{{{crud_router.detail_path_param}}}", tags=[crud_router.name])
    async def get_one(request: Request, id: str):
        return crud_router.get_one(request, id)

    @api.post(crud_router.path, tags=[crud_router.name])
    async def create(request: Request):
        return crud_router.create(request)

    @api.put(f"{crud_router.path}/{{{crud_router.detail_path_param}}}", tags=[crud_router.name])
    async def update(request: Request, id: str):
        return crud_router.update(request, id)

    @api.patch(f"{crud_router.path}/{{{crud_router.detail_path_param}}}", tags=[crud_router.name])
    async def patch(request: Request, id: str):
        return crud_router.patch(request, id)

    @api.delete(f"{crud_router.path}/{{{crud_router.detail_path_param}}}", tags=[crud_router.name])
    async def delete(request: Request, id: str):
        return crud_router.delete(request, id)

