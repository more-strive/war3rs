
void FUN_6f1e89e0(undefined4 param_1,undefined4 *param_2,undefined4 *param_3,undefined4 param_4)

{
  int *piVar1;
  undefined4 local_10;
  undefined4 local_c;
  undefined4 local_8;
  
  piVar1 = (int *)FUN_6f1d1550();
  if (piVar1 == (int *)0x0) {
    return;
  }
  local_10 = *param_2;
  local_c = *param_3;
  local_8 = DAT_6fbb81d4;
  (**(code **)(*piVar1 + 0xb8))();
  FUN_6f03e260(param_4,&local_10,&local_c,1);
  return;
}

