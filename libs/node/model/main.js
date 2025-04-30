/* tslint:disable */
/* eslint-disable */
/* prettier-ignore */
module.exports=require('./index')
class DevupModel{
    constructor(data){
        if(data){
            createModelInstance(this, data)
        }
    }

    static create(data){
        return createModelInstance(new this(), data)
    }
}

module.exports.DevupModel=DevupModel


function createModelInstance(obj, data){
    obj.__devup_name = obj.constructor.name
    if(data){
        for(const key of Object.keys(data)){
            let value = data[key]
            if (value instanceof Date){
                value = value.toISOString()
            }
            obj[key] = value
        }
    }
    return obj
}

module.exports.createModelInstance=createModelInstance


