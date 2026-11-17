
void FUN_6f03d790(undefined8 *param_1)

{
  undefined4 uVar1;
  undefined4 local_1c;
  undefined4 local_18;
  uint uStack_10;
  uint local_c;
  int local_8;
  
  FUN_6f037350();
  uVar1 = FUN_6f10d790(&local_1c);
  FUN_6f03ebf0(&uStack_10,uVar1);
  local_8 = (-(uint)((local_c & 0x7f800000) != 0) & 0x2800000) + local_c;
  FUN_6f0529d0(DAT_6fbb82bc + 0x70);
  local_c = (-(uint)((uStack_10 & 0x7f800000) != 0) & 0x2800000) + uStack_10;
  FUN_6f0529d0(DAT_6fbb82bc + 0x6c);
  uVar1 = DAT_6fbb81d4;
  *param_1 = CONCAT44(local_1c,local_18);
  *(undefined4 *)(param_1 + 1) = uVar1;
  return;
}

