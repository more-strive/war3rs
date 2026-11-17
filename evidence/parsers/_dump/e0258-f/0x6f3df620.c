
undefined4 FUN_6f3df5d0(undefined4 param_1,uint param_2)

{
  int iVar1;
  undefined4 uVar2;
  int *in_ECX;
  
  if (in_ECX[0xc] == 0) {
    FUN_6f038ae0();
  }
  iVar1 = FUN_6f46f440(0x416e6575,0,0,1,1);
  if ((iVar1 != 0) && (param_2 < 0xc)) {
    iVar1 = FUN_6f3dce30(param_2);
    if (iVar1 == 0) {
      return 0x40;
    }
  }
  uVar2 = (**(code **)(*in_ECX + 0x300))(param_2,param_1);
  return uVar2;
}

