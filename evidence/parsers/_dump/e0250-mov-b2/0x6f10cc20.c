
void FUN_6f10cc20(undefined4 param_1)

{
  undefined4 *puVar1;
  undefined4 *puVar2;
  undefined4 *puVar3;
  undefined4 *puVar4;
  undefined4 uVar5;
  int in_ECX;
  undefined1 local_4c [16];
  undefined4 local_3c;
  undefined4 local_38;
  undefined4 local_34;
  undefined4 local_30;
  undefined4 local_2c;
  undefined4 local_28;
  undefined4 local_24;
  undefined4 local_20;
  int local_8;
  
  local_8 = *(int *)(*(int *)(in_ECX + 0x94) + 0x2c);
  local_2c = *(undefined4 *)(local_8 + 0x68);
  local_28 = local_2c;
  local_24 = local_2c;
  local_20 = local_2c;
  puVar1 = (undefined4 *)FUN_6f0529d0(param_1);
  puVar2 = (undefined4 *)FUN_6f0529d0(param_1);
  puVar3 = (undefined4 *)FUN_6f0528b0(param_1);
  puVar4 = (undefined4 *)FUN_6f0528b0(param_1);
  local_3c = *puVar4;
  local_38 = *puVar3;
  local_34 = *puVar2;
  local_30 = *puVar1;
  FUN_6f041860(&local_2c);
  uVar5 = FUN_6f041c60(&local_3c,local_4c);
  FUN_6f0faed0(uVar5);
  return;
}

