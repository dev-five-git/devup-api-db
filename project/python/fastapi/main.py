from fastapi import FastAPI
from devup_api_fastapi import init_devup_api, get_all_models


app = FastAPI()
init_devup_api(app)


@app.get("/devup-models")
def devup_models():
    return [model.name for model in get_all_models()]
