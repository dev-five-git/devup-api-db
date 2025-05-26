/* eslint-disable */
const i=require('./index')
const _save=i.DevupNodeSqlPool.prototype.save
i.DevupNodeSqlPool.prototype.save=async function(obj,tx){
    return Object.assign(obj, await _save.call(this, obj, tx))
}
i.DevupNodeSqlPool.prototype.transaction=async function(callback){
    const tx=await this.begin()
    try {
        await callback(tx)
        await this.commit(tx)
    } catch (e) {
        await this.rollback(tx)
        throw e
    }
}
const _find=i.DevupNodeSqlPool.prototype.find
i.DevupNodeSqlPool.prototype.find=async function(model,tx){
    return _find.call(this, model.__devup_name, tx).then(e=>e.map((e)=>model.create(e)))
}
module.exports=i