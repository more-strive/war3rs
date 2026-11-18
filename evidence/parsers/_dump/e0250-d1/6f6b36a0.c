
undefined4 FUN_6f6b36a0(undefined4 param_1)

{
  int iVar1;
  undefined4 uVar2;
  int *in_ECX;
  undefined1 local_28 [4];
  undefined4 local_24;
  undefined4 local_20;
  undefined4 local_1c;
  undefined4 local_18;
  undefined4 local_14;
  undefined4 local_10;
  undefined4 local_c;
  
  (**(code **)(*in_ECX + 0xa0))(&local_10);
  local_24 = local_10;
  local_20 = local_c;
  local_1c = 0;
  local_18 = DAT_6fb59478;
  local_14 = FUN_6f02a380(0);
  iVar1 = in_ECX[0x2c];
  if ((in_ECX[0xc] & in_ECX[0xb]) == 0xffffffff) {
    uVar2 = 0;
  }
  else {
    uVar2 = FUN_6f044150();
  }
  FUN_6f661060(FUN_6f6b3750,local_28,9,in_ECX[0x2f],local_10,local_c,0x1d,iVar1,uVar2,in_ECX[0x2b],
               0xf,param_1,0x1f);
  return local_1c;
}

