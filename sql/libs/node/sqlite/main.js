/* eslint-disable */
const i=require('./index')
const originalSave=i.DevupNodeSqlPool.prototype.save
i.DevupNodeSqlPool.prototype.save=async function(obj,tx){
    return Object.assign(obj, await originalSave.call(this, obj, tx))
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
module.exports=i