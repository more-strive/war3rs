
void FUN_6f03ebf0(undefined4 *param_1,undefined4 *param_2)

{
  undefined4 *puVar1;
  undefined4 *puVar2;
  undefined4 local_20;
  undefined4 local_1c;
  undefined4 local_18;
  undefined4 local_14 [4];
  
  local_18 = *param_2;
  local_14[0] = local_18;
  puVar1 = (undefined4 *)FUN_6f0527e0(local_14);
  puVar2 = (undefined4 *)FUN_6f0527e0(&local_18);
  local_20 = *puVar2;
  local_1c = *puVar1;
  puVar1 = (undefined4 *)FUN_6f0529d0(&local_1c);
  puVar2 = (undefined4 *)FUN_6f0529d0(&local_20);
  *param_1 = *puVar2;
  param_1[1] = *puVar1;
  return;
}

