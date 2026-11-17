
void FUN_6f1f7c70(undefined4 param_1,undefined4 *param_2)

{
  int *piVar1;
  undefined1 *puVar2;
  undefined1 local_1c [4];
  undefined4 local_18;
  undefined4 local_10;
  undefined4 local_c;
  undefined4 local_8;
  
  piVar1 = (int *)FUN_6f1d1550();
  if (piVar1 != (int *)0x0) {
    puVar2 = local_1c;
    (**(code **)(*piVar1 + 0xb8))(puVar2);
    FUN_6f03b720(puVar2);
    (**(code **)(*piVar1 + 0xb8))();
    local_10 = *param_2;
    local_c = local_18;
    local_8 = DAT_6fbb81d4;
    FUN_6f03b630(&local_10);
  }
  return;
}

