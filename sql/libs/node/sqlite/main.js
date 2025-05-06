/* tslint:disable */
/* eslint-disable */
/* prettier-ignore */

const i = require('./index')
const originalSave = i.DevupNodeSqlPool.prototype.save
i.DevupNodeSqlPool.prototype.save = async function (obj, tx) {
    return Object.assign(obj, await originalSave.call(this, obj, tx))
}
module.exports = i