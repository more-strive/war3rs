
undefined4 FUN_6f1e59c0(undefined4 *param_1,undefined4 *param_2)

{
  undefined1 uVar1;
  undefined4 uVar2;
  
  uVar2 = FUN_6f76e5f0(*param_1,*param_2,0);
  param_1._3_1_ = (undefined1)((uint)uVar2 >> 0x18);
  param_1._2_1_ = (undefined1)((uint)uVar2 >> 0x10);
  param_1._1_1_ = (undefined1)((uint)uVar2 >> 8);
  uVar1 = param_1._1_1_;
  param_1._0_2_ = CONCAT11(param_1._2_1_,param_1._3_1_);
  param_1 = (undefined4 *)CONCAT13((char)uVar2,CONCAT12(uVar1,param_1._0_2_));
  return param_1;
}

