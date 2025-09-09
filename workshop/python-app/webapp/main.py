import json
from os.path import dirname, abspath, join
from fastapi import FastAPI, HTTPException
from fastapi.responses import RedirectResponse


current_dir = dirname(abspath(__file__))
historical_data = join(current_dir, "weather.json")

app = FastAPI()


# load historical json data and serialize it:
with open(historical_data, "r") as f:
    data = json.load(f)


# Accept both GET and HEAD for root, and use 307 for redirect to match browser/HTTP spec
from fastapi import Request
@app.get('/')
async def root(request: Request):
    """
    Allows to open the API documentation in the browser directly instead of
    requiring to open the /docs path.
    """
    return RedirectResponse(url='/docs', status_code=307)


@app.get('/countries')
def countries():
    return list(data.keys())



@app.get('/countries/{country}/{city}/{month}')
def monthly_average(country: str, city: str, month: str):
    try:
        return data[country][city][month]
    except KeyError:
        raise HTTPException(status_code=422, detail="Invalid country, city, or month")