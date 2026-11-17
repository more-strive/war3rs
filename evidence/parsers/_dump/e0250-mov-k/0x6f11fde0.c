
undefined4
FUN_6f11fde0(undefined4 param_1,undefined4 param_2,int param_3,undefined4 *param_4,
            undefined4 param_5,undefined4 param_6)

{
  undefined4 uVar1;
  int in_ECX;
  undefined4 local_1c;
  undefined4 local_18;
  undefined4 local_14;
  undefined4 local_10;
  undefined4 local_c;
  undefined1 local_8 [4];
  
  uVar1 = FUN_6f10d790(local_8);
  FUN_6f03ebf0(&local_10,uVar1);
  local_1c = local_10;
  local_18 = local_c;
  local_14 = *param_4;
  FUN_6f11fba0(param_1,param_2,&local_1c,param_5,param_6);
  if (param_3 != 0) {
    *(undefined4 *)(in_ECX + 0x68) = *(undefined4 *)(param_3 + 0x14);
    *(undefined4 *)(in_ECX + 0x6c) = *(undefined4 *)(param_3 + 0x18);
    return 1;
  }
  *(undefined4 *)(in_ECX + 0x6c) = 0xffffffff;
  *(undefined4 *)(in_ECX + 0x68) = 0xffffffff;
  return 1;
}

