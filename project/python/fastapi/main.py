from fastapi import FastAPI
from devup_api_fastapi import init, get_all_models


app = FastAPI()
init(app)


@app.get("/")
def root():
    return {"message": "Hello World"}



@app.get("/devup-models")
def devup_models():
    return [model.name for model in get_all_models()]
