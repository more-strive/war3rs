
undefined4
FUN_6f773bf0(uint *param_1,undefined4 param_2,undefined4 param_3,uint param_4,uint *param_5,
            undefined4 param_6,int param_7,undefined4 param_8,uint param_9)

{
  uint uVar1;
  uint uVar2;
  undefined4 uVar3;
  int iVar4;
  int *in_ECX;
  uint local_24;
  uint local_20;
  uint local_1c;
  undefined4 local_18;
  undefined4 local_14;
  uint local_10;
  uint local_c;
  uint local_8;
  
  FUN_6f773b90();
  local_18 = param_2;
  local_14 = param_3;
  FUN_6f02f150();
  uVar1 = param_4;
  param_2 = local_18;
  param_3 = local_14;
  if (param_9 == 0) {
    FUN_6f0528b0(DAT_6fbb82bc + 0x70);
    param_9 = ~((int)(param_9 + 0xfd000000 ^ param_9) >> 0x1f) & param_9 + 0xfd800000;
    FUN_6f0528b0(DAT_6fbb82bc + 0x6c);
    local_24 = ~((int)(local_8 + 0xfd000000 ^ local_8) >> 0x1f) & local_8 + 0xfd800000;
    local_20 = param_9;
    local_1c = ~((int)(uVar1 + 0xfd000000 ^ uVar1) >> 0x1f) & uVar1 + 0xfd800000;
    uVar1 = *param_5;
    local_c = ~((int)(uVar1 + 0xfd000000 ^ uVar1) >> 0x1f) & uVar1 + 0xfd800000;
    uVar1 = *param_1;
    local_10 = ~((int)(uVar1 + 0xfd000000 ^ uVar1) >> 0x1f) & uVar1 + 0xfd800000;
    local_8 = local_24;
    uVar3 = FUN_6f11fba0(&local_10,&local_c,&local_24,&DAT_6fbb8240,param_8);
  }
  else {
    param_9 = ~((int)(param_4 + 0xfd000000 ^ param_4) >> 0x1f) & param_4 + 0xfd800000;
    uVar3 = FUN_6f037350();
    uVar1 = *param_5;
    uVar2 = *param_1;
    param_5 = (uint *)(~((int)(uVar1 + 0xfd000000 ^ uVar1) >> 0x1f) & uVar1 + 0xfd800000);
    param_1 = (uint *)(~((int)(uVar2 + 0xfd000000 ^ uVar2) >> 0x1f) & uVar2 + 0xfd800000);
    uVar3 = FUN_6f11fde0(&param_1,&param_5,uVar3,&param_9,&DAT_6fbb8240,param_8);
  }
  iVar4 = (**(code **)(*in_ECX + 0x14))();
  if (param_7 != 0) {
    iVar4 = param_7;
  }
  FUN_6f039010(param_6,iVar4);
  return uVar3;
}

